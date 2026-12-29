def shortlist(packages, candidates):
    return [p for p in candidates if p.score >= 5]


def published(packages):
    return {item.name for item in packages if item.score >= 5}
