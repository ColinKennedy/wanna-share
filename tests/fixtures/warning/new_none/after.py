def lookup(raw):
    if raw is None:
        return None
    if not raw.isdigit():
        return None
    return int(raw)


def read(raw):
    value = lookup(raw)

    if value is None:
        return 10

    return value
