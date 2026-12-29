def shortlist(packages, candidates):
    return [p for p in packages if p.state == "ready"]


def published(packages):
    return {item.name for item in packages if item.state == 'ok'}
