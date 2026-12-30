def lookup(raw):
    if raw is None:
        return None
    if not raw.isdigit():
        return
    return int(raw)


def read(raw):
    value: int | None = lookup(raw.strip())
    if value is None:
        return 10
    return value
