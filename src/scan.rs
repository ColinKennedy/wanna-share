use crate::{Site, Snapshot};
use ruff_python_ast::{
    CmpOp, Comprehension, Expr, Stmt, UnaryOp,
    comparable::{ComparableExpr, ComparableStmt},
    visitor::{self, Visitor},
};
use ruff_text_size::Ranged;
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
};

fn fingerprint(value: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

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
        Expr::Compare(c) if c.ops.len() == 1 => {
            let left = predicate(&c.left, local)?;
            let right = match &c.comparators[0] {
                Expr::StringLiteral(s) => format!("{:?}", s.value.to_str()),
                Expr::NumberLiteral(n) => format!("{:?}", n.value),
                Expr::BooleanLiteral(b) => b.value.to_string(),
                Expr::NoneLiteral(_) => "None".into(),
                _ => return None,
            };
            Some(format!("({left} {} {right})", c.ops[0].as_str()))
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

fn none_branch<'a>(
    previous: Option<&'a Stmt>,
    test: &'a Expr,
) -> Option<(&'a str, Option<&'a Stmt>)> {
    let Expr::Compare(c) = test else { return None };
    if !matches!(&*c.ops, [CmpOp::Is | CmpOp::IsNot]) {
        return None;
    }
    let operand = match (c.left.as_ref(), &c.comparators[0]) {
        (Expr::NoneLiteral(_), value) | (value, Expr::NoneLiteral(_)) => value,
        _ => return None,
    };
    let (value, assignment) = match operand {
        Expr::Name(n) => {
            let (target, value) = match previous? {
                Stmt::Assign(a) if a.targets.len() == 1 => (&a.targets[0], a.value.as_ref()),
                Stmt::AnnAssign(a) => (a.target.as_ref(), a.value.as_deref()?),
                _ => return None,
            };
            if !matches!(target,Expr::Name(var) if var.id==n.id) {
                return None;
            }
            (value, previous)
        }
        _ => (operand, None),
    };
    let Expr::Call(call) = value else { return None };
    let Expr::Name(name) = call.func.as_ref() else {
        return None;
    };
    Some((name.id.as_str(), assignment))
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
                identity: fingerprint(ComparableExpr::from(expr)),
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
            snapshot.filters.insert(
                key.clone(),
                (
                    crate::Filter {
                        iterable: iter.id.to_string(),
                        predicate: shape,
                    },
                    site(test),
                ),
            );
        }
        for (i, statement) in f.body.iter().enumerate() {
            let Stmt::If(branch) = statement else {
                continue;
            };
            if let [Stmt::Return(r)] = branch.body.as_slice()
                && matches!(r.value.as_deref(), None | Some(Expr::NoneLiteral(_)))
            {
                snapshot
                    .guards
                    .entry(key.clone())
                    .or_default()
                    .push(site(&branch.test));
            }
            if let Some((name, assignment)) = none_branch(f.body[..i].last(), &branch.test)
                && counts.get(name) == Some(&1)
                && !f.parameters.iter().any(|p| p.name().as_str() == name)
            {
                let mut caller = site(&branch.test);
                caller.identity = fingerprint((
                    assignment.map(ComparableStmt::from),
                    ComparableStmt::from(statement),
                ));
                snapshot
                    .defaults
                    .entry((path.to_owned(), name.to_owned()))
                    .or_default()
                    .push(caller);
            }
        }
    }
    Ok(())
}
