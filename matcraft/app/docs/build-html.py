"""Turn USER-GUIDE.md into user-guide.html for the app's Help button.

Run from matcraft/app:  python docs/build-html.py
Needs only the Python standard library. Handles the Markdown the guide uses:
headings, paragraphs, nested lists, tables, fenced code, quotes, images,
links, bold, italic and inline code.
"""
import html
import pathlib
import re

DOCS = pathlib.Path(__file__).resolve().parent
SRC = DOCS / "USER-GUIDE.md"
OUT = DOCS / "user-guide.html"


def slug(text):
    text = re.sub(r"<[^>]+>", "", text).strip().lower()
    text = re.sub(r"[^\w\- ]", "", text)
    return text.replace(" ", "-")


def inline(text):
    codes = []

    def keep(m):
        codes.append("<code>" + html.escape(m.group(1)) + "</code>")
        return f"\x00{len(codes) - 1}\x00"

    text = re.sub(r"`([^`]+)`", keep, text)
    text = html.escape(text, quote=False)
    text = re.sub(r"!\[([^\]]*)\]\(([^)]+)\)",
                  lambda m: f'<img src="{m.group(2)}" alt="{m.group(1)}">', text)
    text = re.sub(r"\[([^\]]+)\]\(([^)]+)\)",
                  lambda m: f'<a href="{m.group(2)}">{m.group(1)}</a>', text)
    text = re.sub(r"\*\*(.+?)\*\*", r"<strong>\1</strong>", text)
    text = re.sub(r"(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])", r"<em>\1</em>", text)
    return re.sub(r"\x00(\d+)\x00", lambda m: codes[int(m.group(1))], text)


LIST_RE = re.compile(r"^(\s*)([-*]|\d+\.)\s+(.*)$")


def convert(lines):
    out = []
    para = []
    stack = []  # (indent, tag)
    i = 0

    def flush_para():
        if para:
            out.append("<p>" + inline(" ".join(para)) + "</p>")
            para.clear()

    def close_lists(to_indent=-1):
        while stack and stack[-1][0] > to_indent:
            out.append(f"</li></{stack.pop()[1]}>")

    while i < len(lines):
        line = lines[i]
        s = line.strip()
        if s.startswith("```"):
            flush_para()
            lang = s[3:].strip()
            i += 1
            code = []
            while i < len(lines) and not lines[i].strip().startswith("```"):
                code.append(lines[i].strip() if stack else lines[i])
                i += 1
            out.append(f'<pre class="{lang}"><code>' + html.escape("\n".join(code)) + "</code></pre>")
            i += 1
            continue
        if not s:
            flush_para()
            # a blank line ends a list unless the next line is indented or another item
            nxt = lines[i + 1] if i + 1 < len(lines) else ""
            if stack and not (nxt.startswith(" ") or LIST_RE.match(nxt)):
                close_lists()
            i += 1
            continue
        m = re.match(r"^(#{1,6})\s+(.*)$", s)
        if m and not line.startswith(" "):
            flush_para(); close_lists()
            n = len(m.group(1))
            out.append(f'<h{n} id="{slug(m.group(2))}">{inline(m.group(2))}</h{n}>')
            i += 1
            continue
        if s == "---":
            flush_para(); close_lists()
            out.append("<hr>")
            i += 1
            continue
        if s.startswith("|") and i + 1 < len(lines) and re.match(r"^\s*\|[\s:|-]+\|\s*$", lines[i + 1]):
            flush_para(); close_lists()
            cells = lambda r: [c.strip() for c in r.strip().strip("|").split("|")]
            out.append("<table><thead><tr>" + "".join(f"<th>{inline(c)}</th>" for c in cells(s)) + "</tr></thead><tbody>")
            i += 2
            while i < len(lines) and lines[i].strip().startswith("|"):
                out.append("<tr>" + "".join(f"<td>{inline(c)}</td>" for c in cells(lines[i])) + "</tr>")
                i += 1
            out.append("</tbody></table>")
            continue
        if s.startswith(">"):
            flush_para(); close_lists()
            quote = []
            while i < len(lines) and lines[i].strip().startswith(">"):
                quote.append(lines[i].strip()[1:].strip())
                i += 1
            out.append("<blockquote><p>" + inline(" ".join(quote)) + "</p></blockquote>")
            continue
        m = LIST_RE.match(line)
        if m:
            flush_para()
            indent = len(m.group(1))
            tag = "ol" if m.group(2)[0].isdigit() else "ul"
            if stack and indent <= stack[-1][0]:
                close_lists(indent)
                if stack and stack[-1][0] == indent:
                    out.append("</li><li>" + inline(m.group(3)))
                    i += 1
                    continue
            start = f' start="{m.group(2)[:-1]}"' if tag == "ol" and m.group(2) != "1." else ""
            out.append(f"<{tag}{start}><li>" + inline(m.group(3)))
            stack.append((indent, tag))
            i += 1
            continue
        if stack and line.startswith(" ") and not para:
            out.append("<br>" + inline(s))
            i += 1
            continue
        if stack and not line.startswith(" "):
            close_lists()
        para.append(s)
        i += 1
    flush_para(); close_lists()
    return "\n".join(out)


CSS = """
body{font:16px/1.55 'Segoe UI',system-ui,sans-serif;color:#222;background:#fafafa;margin:0}
main{max-width:920px;margin:0 auto;padding:24px 32px 80px;background:#fff;box-shadow:0 0 12px #0001}
h1{color:#0a6b4f}h2{border-bottom:2px solid #0a6b4f33;padding-bottom:4px;margin-top:2.2em}
img{max-width:100%;border:1px solid #ddd;border-radius:6px;margin:8px 0}
table{border-collapse:collapse;margin:12px 0}td,th{border:1px solid #ccc;padding:5px 10px;text-align:left;vertical-align:top}
th{background:#eef5f2}code{background:#f0f0f0;padding:1px 4px;border-radius:3px}
pre{background:#f4f4f4;padding:10px;overflow:auto}pre code{background:none}
blockquote{border-left:4px solid #0a6b4f;margin:12px 0;padding:4px 14px;background:#f2f8f6}
a{color:#0a6b4f}
"""


def main():
    md = SRC.read_text(encoding="utf-8").splitlines()
    body = convert(md)
    page = ("<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">"
            "<title>MatCraft User Guide</title><style>" + CSS + "</style></head>\n"
            "<body><main>\n" + body + "\n</main></body></html>\n")
    OUT.write_text(page, encoding="utf-8")
    print(f"wrote {OUT.name}: {len(page)} bytes")


if __name__ == "__main__":
    main()
