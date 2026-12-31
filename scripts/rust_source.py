"""Small Rust lexical helpers for architecture checks, preserving source offsets."""

import re

RAW_LITERAL = re.compile(r'(?:br|rb|cr|r)(?P<hashes>#{0,255})"')
# Search for possible delimiters in one pass over ordinary Rust text. Include
# prefixes so a byte or raw literal is masked starting at its first byte.
OPENING = re.compile(r'''/[/*]|b?'|[bc]?"|''' + RAW_LITERAL.pattern)
CHAR_LITERAL = re.compile(
    r"(?:b)?'(?:\\(?:x[0-9A-Fa-f]{2}|u\{[0-9A-Fa-f_]+\}|[^\r\n])|[^\\'\r\n])'"
)


def rust_code(source: str, *, preserve_literals: bool = False) -> str:
    """Blank Rust comments and optionally literals, preserving offsets and CR/LF.

    Identifiers (including raw identifiers), lifetimes, and code punctuation stay
    intact. Literal-preserving callers can inspect field values without treating
    comment markers inside strings as comments. The default remains code-only.
    Callers own any identifier normalization or include-file traversal.
    """
    output = list(source)
    size = len(source)

    def blank(start: int, end: int) -> None:
        for offset in range(start, end):
            if output[offset] not in "\r\n":
                output[offset] = " "

    index = 0
    while opening := OPENING.search(source, index):
        index = opening.start()
        if source.startswith("//", index):
            end = source.find("\n", index + 2)
            end = size if end < 0 else end
            blank(index, end)
            index = end
            continue
        if source.startswith("/*", index):
            depth, end = 1, index + 2
            while end < size and depth:
                if source.startswith("/*", end):
                    depth += 1
                    end += 2
                elif source.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
            blank(index, end)
            index = end
            continue
        raw = RAW_LITERAL.match(source, index)
        if raw:
            delimiter = '"' + raw.group("hashes")
            end = source.find(delimiter, raw.end())
            end = size if end < 0 else end + len(delimiter)
            if not preserve_literals:
                blank(index, end)
            index = end
            continue
        character = CHAR_LITERAL.match(source, index)
        if character:
            if not preserve_literals:
                blank(index, character.end())
            index = character.end()
            continue
        prefix = 1 if source.startswith(('b"', 'c"'), index) else 0
        quote = index + prefix
        if quote < size and source[quote] == '"':
            end, escaped = quote + 1, False
            while end < size:
                character = source[end]
                end += 1
                if character == '"' and not escaped:
                    break
                escaped = character == "\\" and not escaped
                if character != "\\":
                    escaped = False
            if not preserve_literals:
                blank(index, end)
            index = end
            continue
        index += 1
    return "".join(output)
