def lookup(raw):
    if raw is None:
        return None
    if not raw.isdigit():
        return
    if len(raw) > 10:
        return None
    return int(raw)


def read(raw):
    value: int | None = lookup(raw)
    if value is None:
        return 10
    return value


def valid(raw):
    if lookup(raw) is not None:
        return True
    return False
