def lookup(raw):
    if raw is None:
        return None
    return int(raw)


def read(raw, lookup):
    value: int | None = lookup(raw)
    if value is None:
        return 10
    return value
