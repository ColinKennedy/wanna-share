def lookup(raw):
    if raw is None:
        return None
    if not raw.isdigit():
        return
    return int(raw)


def read(raw):
    value: int | None = lookup(raw)
    if value is None:
        return 0
    return value


def valid(raw):
    if lookup(raw) is not None:
        return True
    return False
