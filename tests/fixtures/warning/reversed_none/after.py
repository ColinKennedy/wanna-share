def lookup(raw):
    if raw is None:
        return None
    if not raw.isdigit():
        return
    return int(raw)


def read(raw):
    value: int | None = lookup(raw)
    if None is value:
        return 10
    return value
