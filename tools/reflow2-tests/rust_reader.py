"""A small reader of the Rust reflow2's tests are written in: tokens, then a tree of expressions and statements.

It reads what those tests use. What it does not read raises `SyntaxError`, and a macro whose arguments are no
expressions is read as unknown. Written for `follow.py`.
"""

import re

TOK = re.compile(
    r"""(?P<ws>\s+|//[^\n]*|/\*.*?\*/)|(?P<raw>b?r(?P<h>#*)".*?"(?P=h))|(?P<str>b?"(?:\\.|[^"\\])*")|(?P<life>'[a-z_]\w*(?!'))|(?P<chr>'(?:\\[^']+|[^\\'])')|(?P<num>\d[\d_]*(?:\.\d[\d_]*)?(?:e-?\d+)?(?:_?(?:u8|u16|u32|u64|usize|i32|i64|isize|f64|f32|u128|i8|i16))?)|(?P<id>r\#\w+|[A-Za-z_]\w*)|(?P<p>::|<<|=>|->|==|!=|<=|>=|&&|\|\||\.\.=|\.\.|\+=|-=|\*=|[-+*/%^!&|=<>@.,;:#$?~(){}\[\]])""",
    re.S,
)


def unesc(s):
    """A Rust text as it reads once its escapes are read."""
    s = re.sub("\\\\\\n\\s*", "", s)

    def r(m):
        c = m.group(1)
        if c[0] == "u":
            return chr(int(c[2:-1], 16))
        if c[0] == "x":
            return chr(int(c[1:], 16))
        return {"n": "\n", "t": "\t", "r": "\r", "0": "\x00", "\\": "\\", '"': '"', "'": "'"}[c]

    return re.sub("\\\\(u\\{[0-9a-fA-F]+\\}|x[0-9a-fA-F]{2}|.)", r, s, flags=re.S)


def lex(src):
    """The tokens of a source: a kind, and what it holds."""
    out = []
    i = 0
    while i < len(src):
        m = TOK.match(src, i)
        if not m:
            raise SyntaxError("lex " + src[i : i + 20])
        i = m.end()
        k = m.lastgroup
        if m.group("ws") is not None:
            continue
        t = m.group(0)
        if m.group("raw") is not None:
            q = t.index('"')
            h = len(m.group("h"))
            out.append(("s", t[q + 1 : len(t) - 1 - h]))
        elif m.group("str") is not None:
            out.append(("s", unesc(t[t.index('"') + 1 : -1])))
        elif m.group("life") is not None:
            out.append(("l", t))
        elif m.group("chr") is not None:
            out.append(("s", unesc(t[1:-1])))
        elif m.group("num") is not None:
            n = re.sub(
                "_?(u8|u16|u32|u64|usize|i32|i64|isize|f64|f32|u128|i8|i16)$", "", t
            ).replace("_", "")
            out.append(("n", float(n) if "." in n or "e" in n else int(n)))
        elif m.group("id") is not None:
            out.append(("i", t[2:] if t.startswith("r#") else t))
        else:
            out.append(("p", t))
    out.append(("e", ""))
    return out


class Reader:
    """Reads tokens into a tree of tuples, each opened by the name of what it is."""

    def __init__(s, toks):
        s.t = toks
        s.i = 0

    def pk(s, n=0):
        return s.t[min(s.i + n, len(s.t) - 1)]

    def isp(s, v, n=0):
        return s.pk(n) == ("p", v)

    def isi(s, v, n=0):
        return s.pk(n) == ("i", v)

    def nx(s):
        t = s.pk()
        s.i += 1
        if s.i > len(s.t) + 2:
            raise SyntaxError("past the end")
        return t

    def acc(s, v):
        if s.pk() == ("p", v):
            s.i += 1
            return True
        return False

    def exp(s, v):
        if not s.acc(v):
            raise SyntaxError(f"want {v} at {s.t[s.i:s.i + 8]}")

    def skip_balanced(s):
        o = s.nx()[1]
        c = {"(": ")", "{": "}", "[": "]"}[o]
        d = 1
        a = s.i
        while d:
            t = s.nx()
            if t[0] == "e":
                raise SyntaxError("eof")
            if t[0] == "p" and t[1] in "({[":
                d += 1
            elif t[0] == "p" and t[1] in ")}]":
                d -= 1
        return s.t[a : s.i - 1]

    def ty(s):
        d = 0
        while True:
            t = s.pk()
            if t[0] == "e":
                return
            if t[0] == "p":
                if t[1] == "<":
                    d += 1
                elif t[1] == ">":
                    if d == 0:
                        return
                    d -= 1
                elif t[1] in "([":
                    s.skip_balanced()
                    continue
                elif d == 0 and t[1] in (",", ";", "=", ")", "{", "}", "]", "|", "=>", "=="):
                    return
            elif t == ("i", "else") and d == 0:
                return
            s.i += 1

    def pat(s):
        s.acc("|")
        a = s.pat1()
        while s.isp("|"):
            s.nx()
            a = ("alt", a, s.pat1())
        return a

    def pat1(s):
        t = s.pk()
        if t == ("p", "&"):
            s.nx()
            return s.pat1()
        if t == ("p", "("):
            s.nx()
            l = []
            while not s.acc(")"):
                l.append(s.pat())
                s.acc(",")
            return ("ptup", l)
        if t == ("p", "["):
            s.nx()
            l = []
            while not s.acc("]"):
                l.append(s.pat())
                s.acc(",")
            return ("ptup", l)
        if t == ("p", ".."):
            s.nx()
            return ("prest",)
        if t == ("p", "-"):
            s.nx()
            return ("plit", -s.nx()[1])
        if t[0] in "sn":
            s.nx()
            if s.isp("..=") or s.isp(".."):
                s.nx()
                s.nx()
                return ("pany",)
            return ("plit", t[1])
        if t[0] == "i":
            if t[1] in ("ref", "mut"):
                s.nx()
                return s.pat1()
            if t[1] in ("true", "false"):
                s.nx()
                return ("plit", t[1] == "true")
            path = [s.nx()[1]]
            while s.acc("::"):
                path.append(s.nx()[1])
            if s.isp("("):
                s.nx()
                l = []
                while not s.acc(")"):
                    l.append(s.pat())
                    s.acc(",")
                return ("pctor", path, l)
            if s.isp("{"):
                s.nx()
                f = []
                while not s.acc("}"):
                    if s.acc(".."):
                        continue
                    n = s.nx()[1]
                    if s.acc(":"):
                        f.append((n, s.pat()))
                    else:
                        f.append((n, ("pid", n)))
                    s.acc(",")
                return ("pstruct", path, f)
            if s.acc("@"):
                return ("pat@", path[0], s.pat())
            if len(path) > 1 or path[0][0].isupper():
                return ("ppath", path)
            return ("pany",) if path[0] == "_" else ("pid", path[0])
        raise SyntaxError(f"pat {t}")

    def block(s):
        s.exp("{")
        st = []
        while not s.isp("}"):
            x = s.stmt()
            if x:
                st.append(x)
        s.exp("}")
        return ("block", st)

    def attrs(s):
        while s.isp("#"):
            s.nx()
            s.acc("!")
            s.skip_balanced()

    def stmt(s):
        s.attrs()
        t = s.pk()
        if s.acc(";"):
            return None
        if t[0] == "i":
            if t[1] == "let":
                s.nx()
                p = s.pat()
                if s.acc(":"):
                    s.ty()
                e = None
                el = None
                if s.acc("="):
                    e = s.expr()
                    if s.isi("else"):
                        s.nx()
                        el = s.block()
                s.exp(";")
                return ("let", p, e, el)
            if (
                t[1] in ("use", "type", "mod", "struct", "enum", "impl", "macro_rules", "trait")
                and s.pk(1)[0] in ("i", "p")
                and (s.pk(1)[1] not in (".", "(", "::", "="))
                or t == ("i", "macro_rules")
            ):
                while not s.isp(";") and (not s.isp("{")) and (not s.isp("(")):
                    s.nx()
                if s.isp(";"):
                    s.nx()
                    return None
                s.skip_balanced()
                s.acc(";")
                return None
            if t[1] in ("const", "static"):
                s.nx()
                n = s.nx()[1]
                if n == "fn":
                    s.i -= 1
                else:
                    s.exp(":")
                    s.ty()
                    s.exp("=")
                    e = s.expr()
                    s.exp(";")
                    return ("let", ("pid", n), e, None)
            if t[1] == "fn" or (t[1] in ("async", "pub") and s.isi("fn", 1)):
                return ("fn",) + s.fn()
        e = s.expr(stmt=True)
        if s.acc(";"):
            return ("semi", e)
        return ("expr", e)

    def fn(s):
        while not s.isi("fn"):
            s.nx()
        s.nx()
        n = s.nx()[1]
        if s.isp("<"):
            d = 0
            while True:
                t = s.nx()
                if t == ("p", "<"):
                    d += 1
                if t == ("p", ">"):
                    d -= 1
                    if d == 0:
                        break
        s.exp("(")
        ps = []
        while not s.acc(")"):
            s.attrs()
            if s.isp("&") and (s.isi("self", 1) or s.isi("self", 2) or s.isi("self", 3)):
                while not s.isi("self"):
                    s.nx()
                s.nx()
                ps.append(("pid", "self"))
            elif s.isi("self") or (s.isi("mut") and s.isi("self", 1)):
                while not s.isi("self"):
                    s.nx()
                s.nx()
                ps.append(("pid", "self"))
            else:
                p = s.pat()
                s.exp(":")
                s.ty()
                ps.append(p)
            s.acc(",")
        while not s.isp("{"):
            if s.pk()[0] == "e":
                raise SyntaxError("fn")
            s.nx()
        return (n, ps, s.block())

    BIN = [
        ["||"],
        ["&&"],
        ["==", "!=", "<", ">", "<=", ">="],
        ["|"],
        ["^"],
        ["&"],
        ["<<"],
        ["+", "-"],
        ["*", "/", "%"],
    ]

    def expr(s, ns=False, stmt=False):
        a = s.rng(ns, stmt)
        if s.pk()[0] == "p" and s.pk()[1] in ("=", "+=", "-=", "*="):
            o = s.nx()[1]
            return ("assign", o, a, s.expr(ns))
        return a

    def rng(s, ns, stmt=False):
        if s.isp("..") or s.isp("..="):
            o = s.nx()[1]
            if s.pk()[0] == "p" and s.pk()[1] in ("]", ")", "}", ",", ";"):
                return ("range", None, None, o)
            return ("range", None, s.bin(0, ns), o)
        a = s.bin(0, ns, stmt)
        if s.isp("..") or s.isp("..="):
            o = s.nx()[1]
            if s.pk()[0] == "p" and s.pk()[1] in ("]", ")", "{", ",", ";"):
                return ("range", a, None, o)
            return ("range", a, s.bin(0, ns), o)
        return a

    def bin(s, l, ns, stmt=False):
        if l == len(s.BIN):
            return s.un(ns, stmt)
        a = s.bin(l + 1, ns, stmt)
        if stmt and a[0] in ("if", "match", "for", "while", "loop", "block"):
            return a
        while s.pk()[0] == "p" and s.pk()[1] in s.BIN[l]:
            o = s.nx()[1]
            a = ("bin", o, a, s.bin(l + 1, ns))
        return a

    def un(s, ns, stmt=False):
        if s.isp("&") or s.isp("&&"):
            s.nx()
            if s.isi("mut"):
                s.nx()
            return s.un(ns)
        if s.acc("*"):
            return s.un(ns)
        if s.acc("!"):
            return ("not", s.un(ns))
        if s.acc("-"):
            return ("neg", s.un(ns))
        return s.post(s.prim(ns), ns, stmt)

    def args(s, c=")"):
        l = []
        while not s.acc(c):
            l.append(s.expr())
            if not s.acc(","):
                s.exp(c)
                break
        return l

    def turbo(s):
        if s.isp("::") and s.isp("<", 1):
            s.nx()
            d = 0
            while True:
                t = s.nx()
                if t == ("p", "<"):
                    d += 1
                elif t == ("p", ">"):
                    d -= 1
                    if d == 0:
                        return
                elif t[0] == "e":
                    raise SyntaxError("turbo")

    def post(s, a, ns, stmt=False):
        if stmt and a[0] in ("if", "match", "for", "while", "loop", "block") and (not s.isp(".")):
            return a
        while True:
            if s.acc("."):
                t = s.nx()
                if t[0] == "n":
                    for x in str(t[1]).split("."):
                        a = ("field", a, int(x))
                    continue
                n = t[1]
                s.turbo()
                if s.acc("("):
                    a = ("meth", a, n, s.args())
                else:
                    a = ("field", a, n)
            elif s.acc("?"):
                a = ("try", a)
            elif s.isp("["):
                s.nx()
                e = s.expr()
                s.exp("]")
                a = ("idx", a, e)
            elif s.isp("("):
                s.nx()
                a = ("call", a, s.args())
            elif s.isi("as"):
                s.nx()
                while s.pk()[0] == "i" or s.isp("::"):
                    s.nx()
            else:
                return a

    def prim(s, ns):
        t = s.nx()
        if t[0] in "sn":
            return ("lit", t[1])
        if t[0] == "l":
            s.exp(":")
            return s.prim(ns)
        if t[0] == "p":
            if t[1] == "(":
                if s.acc(")"):
                    return ("tup", [])
                e = s.expr()
                if s.acc(")"):
                    return e
                l = [e]
                s.exp(",")
                return ("tup", l + s.args())
            if t[1] == "[":
                if s.acc("]"):
                    return ("arr", [])
                e = s.expr()
                if s.acc(";"):
                    n = s.expr()
                    s.exp("]")
                    return ("rep", e, n)
                if s.acc("]"):
                    return ("arr", [e])
                s.exp(",")
                return ("arr", [e] + s.args("]"))
            if t[1] == "{":
                s.i -= 1
                return s.block()
            if t[1] in ("|", "||"):
                ps = []
                if t[1] == "|":
                    while not s.acc("|"):
                        ps.append(s.pat1())
                        if s.acc(":"):
                            s.ty()
                        s.acc(",")
                if s.acc("->"):
                    s.ty()
                return ("clo", ps, s.expr(ns))
            if t[1] == "<":
                s.i -= 1
                d = 0
                while True:
                    t = s.nx()
                    if t == ("p", "<"):
                        d += 1
                    elif t == ("p", ">"):
                        d -= 1
                        if d == 0:
                            break
                path = ["<>"]
                while s.acc("::"):
                    path.append(s.nx()[1])
                return ("path", path)
            raise SyntaxError(f"prim {t} {s.t[s.i:s.i + 5]}")
        if t[0] == "e":
            raise SyntaxError("eof")
        n = t[1]
        if n in ("true", "false"):
            return ("lit", n == "true")
        if n == "if":
            c = s.cond()
            b = s.block()
            e = None
            if s.isi("else"):
                s.nx()
                if s.isi("if"):
                    e = s.prim(ns)
                else:
                    e = s.block()
            return ("if", c, b, e)
        if n == "match":
            v = s.expr(ns=True)
            s.exp("{")
            arms = []
            while not s.acc("}"):
                s.attrs()
                p = s.pat()
                g = None
                if s.isi("if"):
                    s.nx()
                    g = s.cond()
                s.exp("=>")
                e = s.expr(stmt=True)
                s.acc(",")
                arms.append((p, g, e))
            return ("match", v, arms)
        if n == "for":
            p = s.pat()
            s.nx()
            e = s.expr(ns=True)
            return ("for", p, e, s.block())
        if n == "while":
            c = s.cond()
            return ("while", c, s.block())
        if n == "loop":
            return ("while", ("lit", True), s.block())
        if n in ("unsafe",) and s.isp("{"):
            return s.block()
        if n == "async":
            if s.isi("move"):
                s.nx()
            if s.isp("{"):
                return s.block()
            return s.prim(ns)
        if n == "move":
            return s.prim(ns)
        if n in ("return", "break"):
            if s.pk()[0] == "p" and s.pk()[1] in (";", "}", ",", ")"):
                return (n, None)
            return (n, s.expr(ns))
        if n == "continue":
            return ("continue", None)
        path = [n]
        while s.isp("::"):
            if s.isp("<", 1):
                s.turbo()
                continue
            s.nx()
            path.append(s.nx()[1])
        if s.isp("!") and s.pk(1)[0] == "p" and (s.pk(1)[1] in "([{"):
            s.nx()
            body = s.skip_balanced()
            return s.macro(path[-1], body)
        if s.isp("{") and (not ns) and path[-1][0].isupper():
            s.nx()
            f = []
            base = None
            while not s.acc("}"):
                s.attrs()
                if s.acc(".."):
                    base = s.expr()
                    continue
                k = str(s.nx()[1])
                f.append((k, s.expr() if s.acc(":") else ("path", [k])))
                s.acc(",")
            return ("struct", path, f, base)
        return ("path", path)

    def cond(s):

        def one():
            if s.isi("let"):
                s.nx()
                p = s.pat()
                s.exp("=")
                return ("iflet", p, s.bin(2, True))
            return s.bin(2, True)

        a = one()
        while s.isp("&&") or s.isp("||"):
            o = s.nx()[1]
            a = ("bin", o, a, one())
        return a

    def macro(s, n, body):
        q = Reader(body + [("e", "")])
        if n == "json":
            return ("json", q.jsn())
        try:
            l = []
            while q.pk()[0] != "e":
                l.append(q.expr())
                if q.acc(";"):
                    l.append(("repeat",))
                    continue
                if not q.acc(","):
                    break
            if q.pk()[0] != "e":
                raise SyntaxError("macro")
        except (SyntaxError, TypeError, IndexError, ValueError):
            return ("unk", "macro " + n)
        return ("mac", n, l)

    def jsn(s):
        t = s.pk()
        if t == ("p", "{"):
            s.nx()
            f = []
            while not s.acc("}"):
                if s.isp("("):
                    s.nx()
                    k = s.expr()
                    s.exp(")")
                elif s.pk()[0] == "s":
                    k = ("lit", s.nx()[1])
                else:
                    k = s.un(True)
                s.exp(":")
                f.append((k, s.jsn()))
                s.acc(",")
            return ("jo", f)
        if t == ("p", "["):
            a = s.i
            s.nx()
            l = []
            while not s.acc("]"):
                l.append(s.jsn())
                s.acc(",")
            if s.pk()[0] == "e" or s.isp(",") or s.isp("}") or s.isp("]"):
                return ("ja", l)
            s.i = a
        if t == ("i", "null"):
            s.nx()
            return ("jnull",)
        return s.expr()
