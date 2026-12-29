use crate::{Site, Snapshot};
use ruff_python_ast::{
    CmpOp, Comprehension, Expr, Stmt, UnaryOp,
    visitor::{self, Visitor},
};
use ruff_text_size::Ranged;
use std::collections::BTreeMap;

// Only normalize references to the local iteration variable. Preserve operand
// order and nesting. Calls and unknown bindings disqualify a filter.
fn predicate(test: &Expr, local: &str) -> Option<String> {
    match test {
        Expr::Name(n) if n.id.as_str() == local => Some("$".to_owned()),
        Expr::Attribute(a) => Some(format!("{}.{}", predicate(&a.value, local)?, a.attr)),
        Expr::UnaryOp(u) if u.op == UnaryOp::Not => {
            Some(format!("not({})", predicate(&u.operand, local)?))
        }
        Expr::BoolOp(b) => {
            let parts = b
                .values
                .iter()
                .map(|v| predicate(v, local))
                .collect::<Option<Vec<_>>>()?;
            Some(format!("{}({})", b.op.as_str(), parts.join(",")))
        }
        _ => None,
    }
}

#[derive(Default)]
struct Filters<'a>(Vec<(&'a Expr, &'a Expr, &'a Expr)>);

impl<'a> Visitor<'a> for Filters<'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        if !matches!(stmt, Stmt::FunctionDef(_) | Stmt::ClassDef(_)) {
            visitor::walk_stmt(self, stmt)
        }
    }
    fn visit_comprehension(&mut self, c: &'a Comprehension) {
        for test in &c.ifs {
            self.0.push((&c.target, &c.iter, test));
        }
        visitor::walk_comprehension(self, c);
    }
}

fn none_branch(assignment: &Stmt, test: &Expr) -> Option<String> {
    let Stmt::Assign(a) = assignment else {
        return None;
    };
    let [Expr::Name(var)] = a.targets.as_slice() else {
        return None;
    };
    let Expr::Call(call) = a.value.as_ref() else {
        return None;
    };
    let Expr::Name(name) = call.func.as_ref() else {
        return None;
    };
    let Expr::Compare(c) = test else { return None };
    if matches!(c.left.as_ref(),Expr::Name(n) if n.id==var.id)
        && matches!(&*c.ops, [CmpOp::Is])
        && matches!(&*c.comparators, [Expr::NoneLiteral(_)])
    {
        Some(name.id.to_string())
    } else {
        None
    }
}

pub fn file(
    path: &str,
    text: &str,
    snapshot: &mut Snapshot,
    ignored: crate::config::Ignored,
    disabled: bool,
) -> Result<(), String> {
    let module = ruff_python_parser::parse_module(text).map_err(|e| e.to_string())?;
    let suppressions = crate::config::Suppressions::read(ignored, disabled, text, module.tokens());
    let mut counts = BTreeMap::new();
    for stmt in module.suite() {
        if let Stmt::FunctionDef(f) = stmt {
            *counts.entry(f.name.as_str()).or_insert(0) += 1;
        }
    }
    let newlines: Vec<_> = text.match_indices('\n').map(|(i, _)| i).collect();
    for stmt in module.suite() {
        let Stmt::FunctionDef(f) = stmt else { continue };
        if counts[f.name.as_str()] != 1 {
            continue;
        }
        let site = |expr: &Expr| {
            let line = newlines.partition_point(|i| *i < usize::from(expr.start())) + 1;
            Site {
                path: path.to_owned(),
                function: f.name.to_string(),
                line,
                ignored: suppressions.at(line),
                expression: text[expr.range()].to_owned(),
            }
        };
        let key = (path.to_owned(), f.name.to_string());
        let mut filters = Filters::default();
        filters.visit_body(&f.body);
        if let [(Expr::Name(local), Expr::Name(iter), test)] = filters.0.as_slice()
            && let Some(shape) = predicate(test, local.id.as_str())
            && shape.contains("$.")
        {
            snapshot
                .filters
                .insert(key.clone(), (format!("{}:{shape}", iter.id), site(test)));
        }
        for (i, statement) in f.body.iter().enumerate() {
            let Stmt::If(branch) = statement else {
                continue;
            };
            if let [Stmt::Return(r)] = branch.body.as_slice()
                && matches!(r.value.as_deref(), Some(Expr::NoneLiteral(_)))
            {
                snapshot
                    .guards
                    .entry(key.clone())
                    .or_default()
                    .push(site(&branch.test));
            }
            if i > 0
                && let Some(name) = none_branch(&f.body[i - 1], &branch.test)
            {
                snapshot
                    .defaults
                    .entry((path.to_owned(), name))
                    .or_default()
                    .push(site(&branch.test));
            }
        }
    }
    Ok(())
}
