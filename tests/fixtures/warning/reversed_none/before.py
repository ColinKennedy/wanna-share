def lookup(raw):
    if raw is None:
        return None
    return int(raw)


def read(raw):
    value: int | None = lookup(raw)
    if None is value:
        return 10
    return value
