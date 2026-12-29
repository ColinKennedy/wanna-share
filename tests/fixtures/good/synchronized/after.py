def search(packages):
    return tuple(p for p in packages if p.enabled and not p.deprecated and not p.archived)


def count(packages):
    return sum(1 for item in packages if item.enabled and not item.deprecated and not item.archived)
