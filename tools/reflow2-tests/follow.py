"""Follow a test of reflow2 0.105.0's on reflow2 0.105.0's program: read the function (`rust_reader.py`), go through it
statement by statement, make each tool call in it on a program that holds its design in memory, and write down every
call with its answer. What a test works out from an answer, to ask the next thing, is worked out the same; a value the
reading does not know is `Unknown`, and a call that would send one is not made and is named.

It reads what reflow2's tests do, not all of Rust: `own_tests.py` says how many it follows to their end.
"""

import copy
import json
import os
import queue
import re
import time

from program import Session, as_kept
from reflow2_source import end_of
from rust_reader import Reader, lex


class Unknown:
    """What the reading does not know: whatever is made of it is unknown too."""

    def __repr__(s):
        return "<?>"


UNKNOWN = Unknown()


class Nothing:
    """Rust's `None`, which a request leaves out, where JSON's null is sent."""

    def __repr__(s):
        return "None"

    def __bool__(s):
        return False


NONE = Nothing()


class Stopped(Exception):
    """The test stopped: it panicked, or an answer was not the one it needs to go on."""

    pass


class Returned(Exception):
    """A `return`, with its value."""

    def __init__(s, v):
        s.v = v


class Broken(Exception):
    """A `break`."""

    pass


class Continued(Exception):
    """A `continue`."""

    pass


class Wrapped:
    """An `Ok` around a result, as a time limit puts one."""

    def __init__(s, v):
        s.v = v


class Refused:
    """An `Err`."""

    def __init__(s, v):
        s.v = v


class Struct(dict):
    """A struct: a request's fields, an answer's, or a type of the test's own."""

    name = ""


class Design:
    """A design a test makes: one program of reflow2's, held in memory, started at its first call. Each call and its answer
    is written down in `log`; before a call of a kept tool, so is the design as it stands, when a tool that is not kept
    has written to it since."""

    def __init__(s, n, log, context):
        (s.n, s.log, s.context, s.session, s.written, s.who) = (n, log, context, None, False, None)

    def call(s, tool, args, meta=None):
        s.session = s.session or Session(s.context.program, s.context.folder)
        if tool in s.context.kept and s.written:
            export = s.session.call("export_graph", {"stamps": True})
            s.log.append({"svc": s.n, "export": export["result"]["structuredContent"]})
            s.written = False
        answer = s.session.call(tool, args, meta)
        kept = {"svc": s.n, "tool": tool, "args": args, **({"meta": meta} if meta else {})}
        s.log.append(
            json.loads(json.dumps({**kept, **as_kept(tool, json.loads(json.dumps(answer)))}))
        )
        if "error" in answer:
            error = answer["error"]
            return Refused(Struct(message=error["message"], code=error["code"]))
        result = answer["result"]
        writes = tool not in s.context.kept and tool not in s.context.reads
        s.written = s.written or (writes and not result.get("isError"))
        return Struct(
            structured_content=result.get("structuredContent", NONE),
            is_error=result.get("isError", False),
            content=result.get("content", []),
            meta=result.get("_meta", NONE),
        )

    def stop(s):
        if s.session:
            s.session.stop()


def with_made_up_people(text):
    """A test's source with the real person some of reflow2's tests name made a made-up one: the captures hold no one."""
    for real, made_up in (
        ("Anthony Sligar", "Ann Weaver"),
        ("Anthony", "Ann"),
        ("who:ajs", "who:ann"),
        # A person one of reflow2's tests describes: another name and another trade, as long and in the same place in order.
        ("who:alex", "who:adam"),
        ("Alex", "Adam"),
    ):
        text = text.replace(real, made_up)
    return re.sub(r"Software engineer; \w+ degree\.", "Bridge inspector; plays the cello.", text)


class TestFile:
    """A file of reflow2's tests: its functions, its methods, its constants and its macros, each read when first asked."""

    def __init__(s, source, path):
        (s.source, s.path, s.fns, s.meths, s.consts, s.macros, s.read) = (
            source,
            path,
            {},
            {},
            {},
            {},
            {},
        )
        text = with_made_up_people(source.read(path))
        for match in re.finditer(r"^[ \t]*(?:pub(?:\([^)]*\))? )?(?:async )?fn (\w+)", text, re.M):
            opens = text.find("{", match.end())
            if opens < 0:
                continue
            whole = text[match.start() : end_of(text, opens)]
            of_a_type = re.match(r"[^(]*\([^,)]*\bself\b", whole)
            (s.meths if of_a_type else s.fns).setdefault(match.group(1), whole)
        for match in re.finditer(r"^(?:pub )?(?:const|static) (\w+)\s*:[^=]*=\s*", text, re.M):
            s.consts[match.group(1)] = text[match.end() :]
        for match in re.finditer(r"macro_rules!\s*(\w+)\s*\{", text):
            s.macros[match.group(1)] = text[match.end() - 1 : end_of(text, match.end() - 1)]

    def _parsed(s, among, name):
        if name not in among:
            return None
        key = (among is s.meths, name)
        if key not in s.read:
            try:
                s.read[key] = Reader(lex(among[name])).fn()
            except (SyntaxError, IndexError, TypeError, ValueError):
                s.read[key] = None
        return s.read[key]

    def fn(s, name):
        return s._parsed(s.fns, name)

    def meth(s, name):
        return s._parsed(s.meths, name)

    def beside(s, path):
        return s.source.read(os.path.normpath(os.path.join(os.path.dirname(s.path), path)))


def as_json(v, instruct=False):
    if v is NONE or v is None:
        return None
    if isinstance(v, Refused):
        return UNKNOWN
    if isinstance(v, dict):
        o = {}
        for k, x in v.items():
            if x is NONE and isinstance(v, Struct):
                continue
            y = as_json(x)
            if y is UNKNOWN:
                return UNKNOWN
            o[k] = y
        return o
    if isinstance(v, (list, tuple)):
        l = [as_json(x) for x in v]
        return UNKNOWN if any((x is UNKNOWN for x in l)) else l
    if isinstance(v, (str, int, float, bool)):
        return v
    return UNKNOWN


class Follower:
    """Follows one test function, statement by statement, each tool call in it made on a real program."""

    def __init__(s, f, log, context):
        s.f = f
        s.log = log
        s.context = context
        s.tools = context.tools
        s.asserts = [0, 0]
        s.srv = []
        s.missed = []
        s.end = time.time() + 60
        s.steps = 0

    def new(s):
        x = Design(len(s.srv), s.log, s.context)
        s.srv.append(x)
        return x

    def run(s, name):
        fn = s.f.fn(name)
        if not fn:
            return "not read"
        try:
            s.block(fn[2], [{}])
            return "ran"
        except Returned:
            return "ran"
        except Stopped as e:
            return "panic: " + str(e)[:200]
        except (Broken, Continued):
            return "ran"
        except queue.Empty:
            return "timeout"
        except RecursionError:
            return "recursion"
        finally:
            for x in s.srv:
                x.stop()

    def look(s, n, env):
        for e in reversed(env):
            if n in e:
                return e[n]
        if n in s.f.consts:
            try:
                v = s.ev(Reader(lex(s.f.consts[n][:200000].split(";\n")[0] + ";")).expr(), [{}])
            except Exception:
                v = UNKNOWN
            return v
        return UNKNOWN

    def bind(s, p, v, env, test=False):
        k = p[0]
        if k == "pid":
            if v is NONE and test == "some":
                return False
            env[-1][p[1]] = v
            return True
        if k in ("pany", "prest"):
            return True
        if k == "ptup":
            if not isinstance(v, (list, tuple)):
                for q in p[1]:
                    s.bind(q, UNKNOWN, env)
                return not test
            if ("prest",) not in p[1] and len(p[1]) != len(v):
                return False
            return all([s.bind(q, x, env, test) for q, x in zip(p[1], v)])
        if k == "pctor":
            c = p[1][-1]
            if c == "Some":
                if v is NONE or v is None:
                    return False
                return s.bind(p[2][0], v, env, test)
            if c == "Ok":
                if isinstance(v, Wrapped):
                    v = v.v
                    return s.bind(p[2][0], v, env, test)
                if isinstance(v, Refused):
                    return False
                return s.bind(p[2][0] if p[2] else ("pany",), v, env, test)
            if c == "Err":
                if not isinstance(v, Refused):
                    return False
                return s.bind(p[2][0], v.v, env, test)
            if c in ("String", "Array", "Object", "Number", "Bool"):
                want = {
                    "String": str,
                    "Array": list,
                    "Object": dict,
                    "Number": (int, float),
                    "Bool": bool,
                }[c]
                return isinstance(v, want) and s.bind(p[2][0], v, env, test)
            if c == "McpError":
                return s.bind(p[2][0], v, env, test)
            for q in p[2]:
                s.bind(q, UNKNOWN, env)
            return False
        if k == "ppath":
            if p[1][-1] == "None":
                return v is NONE
            if p[1][-1] == "Null":
                return v is None
            return False
        if k == "plit":
            return v == p[1]
        if k == "alt":
            return s.bind(p[1], v, env, test) or s.bind(p[2], v, env, test)
        if k == "pstruct":
            for n, q in p[2]:
                s.bind(q, v.get(n, UNKNOWN) if isinstance(v, dict) else UNKNOWN, env)
            return True
        return True

    def block(s, b, env):
        env = env + [{}]
        r = ()
        for st in b[1]:
            s.steps += 1
            if s.steps > 200000 or time.time() > s.end:
                raise Stopped("too long")
            k = st[0]
            r = ()
            if k == "let":
                v = s.ev(st[2], env) if st[2] else UNKNOWN
                if st[3] is not None:
                    if not s.bind(st[1], v, env, True):
                        s.ev(st[3], env)
                else:
                    s.bind(st[1], v, env)
            elif k == "fn":
                env[-1][st[1]] = ("userfn", st[1:], env)
            elif k == "semi":
                s.ev(st[1], env)
            else:
                r = s.ev(st[1], env)
        return r

    def truth(s, v):
        return v is not UNKNOWN and v is not NONE and (v is not None) and bool(v)

    def userfn(s, fn, args, env=None):
        n, ps, body = fn
        e = {}
        if len(ps) != len(args):
            return UNKNOWN
        for p, a in zip(ps, args):
            s.bind(p, a, [e])
        try:
            return s.block(body, (env or []) + [e])
        except Returned as r:
            return r.v

    def clo(s, c, args):
        if callable(c):
            return c(*args)
        if isinstance(c, tuple) and c and (c[0] == "closure"):
            e = {}
            ps = c[1]
            for p, a in zip(ps, args):
                s.bind(p, a, [e])
            try:
                return s.ev(c[2], c[3] + [e])
            except Returned as r:
                return r.v
        if isinstance(c, tuple) and c and (c[0] == "userfn"):
            return s.userfn(c[1], args, c[2])
        if isinstance(c, tuple) and c and (c[0] == "fnname"):
            return s.userfn(s.f.fn(c[1]), args)
        if isinstance(c, tuple) and c and (c[0] == "pathv") and args:
            if c[1][-1] in (
                "to_string",
                "to_owned",
                "from",
                "into",
                "new",
                "clone",
                "as_str",
                "String",
            ):
                return args[0]
            return s.m2(args[0], c[1][-1], [])
        return UNKNOWN

    def tool(s, svc, name, args, meta=None):
        a = as_json(args)
        if a is UNKNOWN or not isinstance(a, dict):
            s.missed.append(name)
            return UNKNOWN
        return svc.call(
            name, a, as_json(meta) if meta else {"reflow2/writes_for": svc.who} if svc.who else None
        )

    def fmt(s, args, env):
        if not args or args[0][0] != "lit":
            return UNKNOWN
        f = args[0][1]
        rest = [s.ev(a, env) for a in args[1:] if a[0] != "assign"]
        named = {a[2][1][0]: s.ev(a[3], env) for a in args[1:] if a[0] == "assign"}
        it = iter(rest)
        bad = []

        def r(m):
            t = m.group(0)
            if t in ("{{", "}}"):
                return t[0]
            n = m.group(1) or ""
            n, _, sp = n.partition(":")
            v = (
                rest[int(n)]
                if n.isdigit() and int(n) < len(rest)
                else named[n] if n in named else s.look(n, env) if n else next(it, UNKNOWN)
            )
            if v is UNKNOWN or isinstance(v, Refused):
                bad.append(1)
                return ""
            m2 = re.match("^0(\\d+)$", sp)
            if m2 and isinstance(v, int):
                return str(v).zfill(int(m2.group(1)))
            if isinstance(v, str):
                return json.dumps(v, ensure_ascii=False) if sp == "?" else v
            if isinstance(v, bool):
                return "true" if v else "false"
            if isinstance(v, (dict, list)):
                return json.dumps(as_json(v))
            if isinstance(v, float) and v == int(v):
                return str(int(v))
            return str(v)

        o = re.sub("\\{\\{|\\}\\}|\\{([^{}]*)\\}", r, f)
        return UNKNOWN if bad else o

    def ev(s, e, env):
        k = e[0]
        if k == "lit":
            return e[1]
        if k == "path":
            p = e[1]
            if len(p) == 1:
                if p[0] == "None":
                    return NONE
                v = s.look(p[0], env)
                if v is UNKNOWN and p[0] in s.f.fns:
                    return ("fnname", p[0])
                return v
            if p[-1] == "Null":
                return None
            if p[-1] == "NAMES":
                return UNKNOWN
            return ("pathv", p)
        if k == "json":
            return s.jv(e[1], env)
        if k == "tup":
            return tuple((s.ev(x, env) for x in e[1]))
        if k == "arr":
            return [s.ev(x, env) for x in e[1]]
        if k == "rep":
            n = s.ev(e[2], env)
            return [s.ev(e[1], env)] * n if isinstance(n, int) else UNKNOWN
        if k == "block":
            return s.block(e, env)
        if k == "struct":
            o = Struct()
            o.name = e[1][-1]
            if e[3] is not None:
                b = s.ev(e[3], env)
                if isinstance(b, dict):
                    o.update(b)
            for n, x in e[2]:
                o[n] = s.ev(x, env)
            return o
        if k == "clo":
            return ("closure", e[1], e[2], env)
        if k == "not":
            v = s.ev(e[1], env)
            return UNKNOWN if v is UNKNOWN else not s.truth(v)
        if k == "neg":
            v = s.ev(e[1], env)
            return -v if isinstance(v, (int, float)) else UNKNOWN
        if k == "try":
            v = s.ev(e[1], env)
            if isinstance(v, Refused):
                raise Returned(v)
            if v is NONE:
                raise Returned(NONE)
            return v
        if k == "return":
            raise Returned(s.ev(e[1], env) if e[1] else ())
        if k == "break":
            raise Broken()
        if k == "continue":
            raise Continued()
        if k == "if":
            env2 = env + [{}]
            c = s.cond(e[1], env2)
            if s.truth(c):
                return s.block(e[2], env2)
            return s.ev(e[3], env) if e[3] else ()
        if k == "iflet":
            return s.cond(e, env)
        if k == "match":
            v = s.ev(e[1], env)
            for p, g, x in e[2]:
                env2 = env + [{}]
                if v is UNKNOWN and p[0] == "pctor" and (p[1][-1] in ("Ok", "Some")):
                    s.bind(p[2][0], UNKNOWN, env2)
                    return s.ev(x, env2)
                if s.bind(p, v, env2, "some") and (g is None or s.truth(s.cond(g, env2))):
                    return s.ev(x, env2)
            return UNKNOWN
        if k == "for":
            v = s.ev(e[2], env)
            if isinstance(v, dict):
                v = list(v.items())
            if not isinstance(v, (list, tuple, range)):
                s.missed.append("a loop")
                return ()
            for x in v:
                env2 = env + [{}]
                s.bind(e[1], x, env2)
                try:
                    s.block(e[3], env2)
                except Broken:
                    break
                except Continued:
                    continue
            return ()
        if k == "while":
            for _ in range(500):
                env2 = env + [{}]
                if not s.truth(s.cond(e[1], env2)):
                    break
                try:
                    s.block(e[2], env2)
                except Broken:
                    break
                except Continued:
                    continue
            return ()
        if k == "range":
            a = s.ev(e[1], env) if e[1] else 0
            b = s.ev(e[2], env) if e[2] else None
            if isinstance(a, int) and (b is None or isinstance(b, int)):
                return range(a, b + (e[3] == "..=") if b is not None else 10**9)
            return UNKNOWN
        if k == "assign":
            v = s.ev(e[3], env)
            t = e[2]
            if t[0] == "path":
                for q in reversed(env):
                    if t[1][0] in q:
                        if e[1] == "=":
                            q[t[1][0]] = v
                        else:
                            try:
                                q[t[1][0]] = {
                                    "+=": lambda a, b: a + b,
                                    "-=": lambda a, b: a - b,
                                    "*=": lambda a, b: a * b,
                                }[e[1]](q[t[1][0]], v)
                            except TypeError:
                                q[t[1][0]] = UNKNOWN
                        break
            elif t[0] in ("idx", "field"):
                o = s.ev(t[1], env)
                i = t[2] if t[0] == "field" else s.ev(t[2], env)
                try:
                    o[i] = v
                except Exception:
                    pass
            return ()
        if k == "bin":
            return s.binop(e, env)
        if k == "idx":
            o = s.ev(e[1], env)
            i = s.ev(e[2], env)
            if o is UNKNOWN or i is UNKNOWN:
                return UNKNOWN
            if isinstance(i, range):
                try:
                    return o[i.start : min(i.stop, len(o))]
                except TypeError:
                    return UNKNOWN
            if isinstance(o, dict):
                return o.get(i) if isinstance(i, str) else UNKNOWN
            if isinstance(o, (list, tuple)):
                return (o[i] if i < len(o) else None) if isinstance(i, int) else None
            return None
        if k == "field":
            o = s.ev(e[1], env)
            if isinstance(o, (tuple, list)) and isinstance(e[2], int):
                return o[e[2]] if e[2] < len(o) else UNKNOWN
            if e[2] == "await":
                return o
            if isinstance(o, dict):
                return o.get(e[2], UNKNOWN)
            return UNKNOWN
        if k == "mac":
            return s.mac(e, env)
        if k == "call":
            return s.callf(e, env)
        if k == "meth":
            return s.meth(e, env)
        return UNKNOWN

    def cond(s, c, env):
        if c[0] == "iflet":
            v = s.ev(c[2], env)
            return s.bind(c[1], v, env, "some") if v is not UNKNOWN else False
        if c[0] == "bin" and c[1] == "&&":
            return s.truth(s.cond(c[2], env)) and s.truth(s.cond(c[3], env))
        return s.ev(c, env)

    def binop(s, e, env):
        o = e[1]
        a = s.ev(e[2], env)
        if o == "&&":
            if a is UNKNOWN:
                return UNKNOWN
            return s.truth(a) and s.truth(s.ev(e[3], env))
        if o == "||":
            if s.truth(a):
                return True
            return s.truth(s.ev(e[3], env))
        b = s.ev(e[3], env)
        if a is UNKNOWN or b is UNKNOWN:
            return UNKNOWN
        try:
            return {
                "==": lambda: a == b,
                "!=": lambda: a != b,
                "<": lambda: a < b,
                ">": lambda: a > b,
                "<=": lambda: a <= b,
                ">=": lambda: a >= b,
                "+": lambda: a + b,
                "-": lambda: a - b,
                "*": lambda: a * b,
                "/": lambda: a // b if isinstance(a, int) and isinstance(b, int) else a / b,
                "%": lambda: a % b,
                "<<": lambda: a << b,
            }[o]()
        except Exception:
            return UNKNOWN

    def jv(s, j, env):
        if j[0] == "jnull":
            return None
        if j[0] == "jo":
            o = {}
            for k, v in j[1]:
                k = s.ev(k, env)
                v = s.jv(v, env)
                if k is UNKNOWN:
                    return UNKNOWN
                o[k] = None if v is NONE else v
            return o
        if j[0] == "ja":
            return [s.jv(x, env) for x in j[1]]
        v = s.ev(j, env)
        return None if v is NONE else list(v) if isinstance(v, tuple) else v

    def mac(s, e, env):
        n, a = (e[1], e[2])
        if n == "format":
            return s.fmt(a, env)
        if n == "vec":
            if len(a) == 3 and a[1] == ("repeat",):
                k = s.ev(a[2], env)
                return [s.ev(a[0], env)] * k if isinstance(k, int) else UNKNOWN
            return [s.ev(x, env) for x in a]
        if n in ("println", "eprintln", "print", "debug_assert", "todo", "unreachable"):
            return ()
        if n == "panic":
            raise Stopped("panic!")
        if n in ("assert", "assert_eq", "assert_ne"):
            v = [s.ev(x, env) for x in a[: 1 if n == "assert" else 2]]
            if any((x is UNKNOWN or isinstance(x, Refused) for x in v)):
                return ()
            ok = (
                s.truth(v[0])
                if n == "assert"
                else (
                    as_json(v[0]) == as_json(v[1])
                    if n == "assert_eq"
                    else as_json(v[0]) != as_json(v[1])
                )
            )
            s.asserts[0 if ok else 1] += 1
            return ()
        if n == "matches":
            return UNKNOWN
        if n in ("concat",):
            return "".join((str(s.ev(x, env)) for x in a))
        if n == "include_str":
            p = s.ev(a[0], env)
            try:
                return s.f.beside(p)
            except Exception:
                return UNKNOWN
        if n in s.f.macros and len(a) == 3 and (a[1][0] == "path") and (a[1][1][-1] in s.tools):
            o = s.ev(a[0], env)
            if isinstance(o, Design):
                r = s.tool(o, a[1][1][-1], s.ev(a[2], env))
                if isinstance(r, Refused) or r is UNKNOWN:
                    raise Stopped("refused in " + n)
                return r.get("structured_content")
        if n in s.f.macros and a:
            v = s.ev(a[0], env)
            if v is UNKNOWN:
                return UNKNOWN
            if isinstance(v, Refused):
                if "expect_err" in s.f.macros[n] or "unwrap_err" in s.f.macros[n]:
                    return v.v
                raise Stopped(
                    "refused: " + str(v.v.get("message", ""))[:150]
                    if isinstance(v.v, dict)
                    else "err"
                )
            c = v.get("structured_content") if isinstance(v, Struct) else v
            if v and isinstance(v, Struct) and (v.get("is_error") is True):
                raise Stopped("error reply")
            m = re.search('\\["(items|defects)"\\]\\s*\\.clone', s.f.macros[n])
            return c.get(m.group(1)) if m and isinstance(c, dict) else c
        return UNKNOWN

    def callf(s, e, env):
        f = e[1]
        if f[0] == "path":
            p = f[1]
            n = p[-1]
            if n in ("Some", "Ok", "Parameters", "Box", "String", "Value", "Arc") and len(p) == 1:
                return s.ev(e[2][0], env)
            if n == "Err":
                return Refused(s.ev(e[2][0], env))
            if len(p) > 1:
                q = p[-2]
                if q == "ReflowService" and n in (
                    "in_memory",
                    "in_memory_as",
                    "in_memory_on_clock",
                    "new",
                    "new_reporting",
                ):
                    if n in ("new", "new_reporting"):
                        s.missed.append("a design on disk")
                    x = s.new()
                    if n == "in_memory_as":
                        x.gid = s.ev(e[2][0], env)
                    return x
                a = [s.ev(x, env) for x in e[2]]
                if n == "duplex":
                    c = {"srv": None}
                    return (c, c)
                if q == "String" and n == "new":
                    return ""
                if q in ("Vec", "BTreeMap", "HashMap", "BTreeSet", "HashSet", "Map") and n in (
                    "new",
                    "with_capacity",
                ):
                    return [] if q in ("Vec", "BTreeSet", "HashSet") else {}
                if q in ("CallToolRequestParams", "CallToolRequestParam"):
                    return Struct(name=a[0], arguments={})
                if n in ("from_value", "to_value", "from", "new") and a:
                    if q in ("serde_json", "Value", "String", "Arc", "Box", "Some", "Map", "Cow"):
                        return a[0]
                if n == "from_str" and a and isinstance(a[0], str):
                    try:
                        return json.loads(a[0])
                    except ValueError:
                        return Refused("json")
                if n in ("to_string", "to_string_pretty") and a:
                    j = as_json(a[0])
                    return UNKNOWN if j is UNKNOWN else json.dumps(j)
                if n == "from_iter" and a:
                    return a[0]
                if n == "spawn":
                    return UNKNOWN
                if n == "timeout" and len(a) == 2:
                    return Wrapped(a[1])
                if (
                    n in ("pin", "new")
                    and len(a) == 1
                    and (q in ("Box", "Arc", "Parameters", "Mutex", "RefCell"))
                ):
                    return a[0]
                if n == "default":
                    return Struct()
                if n in s.f.fns:
                    fn = s.f.fn(n)
                    return s.userfn(fn, a) if fn else UNKNOWN
                if q[0].isupper() and len(a) == 1 and False:
                    return a[0]
                if n in ("Text", "String", "Object", "Array", "Bool", "Number") and a:
                    return a[0]
                return UNKNOWN
            a = [s.ev(x, env) for x in e[2]]
            v = s.look(n, env)
            if isinstance(v, tuple) and v and (v[0] in ("closure", "userfn")):
                return s.clo(v, a)
            if n in s.f.fns:
                fn = s.f.fn(n)
                return s.userfn(fn, a) if fn else UNKNOWN
            if n[0].isupper():
                return a[0] if len(a) == 1 else tuple(a)
            return UNKNOWN
        v = s.ev(f, env)
        a = [s.ev(x, env) for x in e[2]]
        return s.clo(v, a)

    def meth(s, e, env):
        o = s.ev(e[1], env)
        n = e[2]
        al = e[3]
        if isinstance(o, Design) and n == "serving_for" and (len(al) == 2):
            w = s.ev(al[0], env)
            o.who = w if isinstance(w, str) else None
            try:
                return s.ev(al[1], env)
            finally:
                o.who = None
        if isinstance(o, Design):
            if n in s.tools:
                a = s.ev(al[0], env) if al else Struct()
                r = s.tool(o, n, a)
                if isinstance(r, Struct) and r.get("is_error") is True:
                    t = r["content"][0].get("text", "") if r["content"] else ""
                    return Refused(Struct(message=t, code=0))
                return r
            if n == "serve":
                a = s.ev(al[0], env)
                for c in a if isinstance(a, tuple) else [a]:
                    if isinstance(c, dict):
                        c["srv"] = o
                return UNKNOWN
            if n == "call_tool":
                pass
            elif n.startswith("with") or n.startswith("for_") or n in ("clone", "session"):
                s.missed.append(n) if n.startswith(("with_", "for_")) else None
                return o
            elif n in ("unwrap", "expect", "await"):
                return o
            else:
                return UNKNOWN
        if n == "serve" and al:
            a = s.ev(al[0], env)
            for c in a if isinstance(a, tuple) else [a]:
                if isinstance(c, dict) and c.get("srv"):
                    return ("client", c["srv"])
            return UNKNOWN
        if n == "call_tool" and al:
            sv = (
                o[1]
                if isinstance(o, tuple) and len(o) == 2 and (o[0] == "client")
                else o if isinstance(o, Design) else None
            )
            q = s.ev(al[0], env)
            if sv is None or not isinstance(q, dict):
                return UNKNOWN
            nm = q.get("name")
            if not isinstance(nm, str):
                s.missed.append("?")
                return UNKNOWN
            ar = q.get("arguments")
            ar = {} if ar is NONE or (ar is UNKNOWN and False) else ar
            return s.tool(sv, nm, ar, q.get("meta") if isinstance(q.get("meta"), dict) else None)
        if isinstance(o, tuple) and len(o) == 2 and (o[0] == "client") and isinstance(o[1], Design):
            if n in ("clone", "unwrap", "expect", "peer"):
                return o
            return UNKNOWN
        if isinstance(o, Struct) and s.f.meth(n):
            return s.userfn(s.f.meth(n), [o] + [s.ev(x, env) for x in al])
        if isinstance(o, Struct) and "name" in o and ("arguments" in o) and (n == "with_arguments"):
            o["arguments"] = s.ev(al[0], env)
            return o
        if isinstance(o, Wrapped):
            return o if n in ("await", "map_err") else o.v
        if isinstance(o, Refused):
            if n in ("unwrap", "expect"):
                raise Stopped("refused: " + str(o.v)[:200])
            if n in ("unwrap_err", "expect_err"):
                return o.v
            if n == "is_err":
                return True
            if n == "is_ok":
                return False
            if n == "err":
                return o.v
            if n == "ok":
                return NONE
            if n == "unwrap_or_else":
                return s.clo(s.ev(al[0], env), [o.v])
            if n in ("map_err",):
                return Refused(s.clo(s.ev(al[0], env), [o.v]))
            if n in ("unwrap_or",):
                return s.ev(al[0], env)
            return o
        if o is UNKNOWN:
            for x in al:
                if x[0] != "clo":
                    s.ev(x, env)
            return UNKNOWN
        if n in (
            "unwrap",
            "expect",
            "into",
            "clone",
            "to_owned",
            "as_ref",
            "as_mut",
            "iter",
            "iter_mut",
            "into_iter",
            "as_str",
            "as_array",
            "as_object",
            "as_array_mut",
            "as_object_mut",
            "cloned",
            "copied",
            "collect",
            "await",
            "as_bytes",
            "as_u64",
            "as_i64",
            "as_f64",
            "as_bool",
            "borrow",
            "borrow_mut",
            "lock",
            "as_deref",
            "to_vec",
            "unwrap_or_default",
            "by_ref",
            "ok",
            "boxed",
            "as_slice",
            "into_owned",
            "as_text",
            "clone_into",
            "lines_",
            "with_echo",
            "as_deref_mut",
        ):
            if n in ("unwrap", "expect"):
                if o is NONE or o is None:
                    raise Stopped("unwrap on nothing")
                return o
            if n == "as_str":
                return o if isinstance(o, str) else NONE
            if n == "as_array":
                return o if isinstance(o, list) else NONE
            if n == "as_object":
                return o if isinstance(o, dict) else NONE
            if n in ("as_u64", "as_i64"):
                return o if isinstance(o, int) and (not isinstance(o, bool)) else NONE
            if n == "as_f64":
                return o if isinstance(o, (int, float)) and (not isinstance(o, bool)) else NONE
            if n == "as_bool":
                return o if isinstance(o, bool) else NONE
            if n in ("iter", "iter_mut", "into_iter") and isinstance(o, dict):
                return list(o.items())
            if n == "clone" and isinstance(o, (dict, list)):
                try:
                    return copy.deepcopy(o)
                except Exception:
                    return o
            if n == "unwrap_or_default" and o is NONE:
                return UNKNOWN
            if (
                n == "collect"
                and isinstance(o, list)
                and o
                and all((isinstance(x, tuple) and len(x) == 2 and isinstance(x[0], str) for x in o))
                and False
            ):
                return dict(o)
            return o
        a = [s.ev(x, env) for x in al]
        try:
            return s.m2(o, n, a)
        except (Stopped, Returned, Broken, Continued, queue.Empty):
            raise
        except Exception:
            return UNKNOWN

    def m2(s, o, n, a):
        T = s.truth
        f = lambda *x: s.clo(a[-1], x)
        if n == "unwrap_err" or n == "expect_err":
            raise Stopped("not refused")
        if n == "is_err":
            return False
        if n == "is_ok":
            return True
        if n == "err":
            return NONE
        if n == "map_err":
            return o
        if n == "unwrap_or_else":
            return o if o is not NONE else s.clo(a[0], [])
        if n == "unwrap_or":
            return a[0] if o is NONE or (o is None and False) else o
        if n == "to_string":
            if isinstance(o, str):
                return o
            if isinstance(o, bool):
                return str(o).lower()
            if isinstance(o, (dict, list)):
                j = as_json(o)
                return (
                    UNKNOWN
                    if j is UNKNOWN
                    else json.dumps(j, ensure_ascii=False, separators=(",", ":"))
                )
            if isinstance(o, (int, float)):
                return str(o)
            return UNKNOWN
        if n == "is_some":
            return o is not NONE
        if n == "is_none":
            return o is NONE
        if n in ("is_some_and", "is_ok_and"):
            return o is not NONE and T(f(o))
        if n in ("is_null",):
            return o is None
        if n == "is_string":
            return isinstance(o, str)
        if n == "is_array":
            return isinstance(o, list)
        if n == "is_object":
            return isinstance(o, dict)
        if n == "is_number":
            return isinstance(o, (int, float))
        if n == "get":
            if isinstance(o, dict):
                return o[a[0]] if a[0] in o else NONE
            if isinstance(o, (list, tuple)):
                return o[a[0]] if a[0] < len(o) else NONE
            return NONE
        if n == "pointer":
            for p in a[0].strip("/").split("/"):
                p = p.replace("~1", "/").replace("~0", "~")
                if isinstance(o, dict) and p in o:
                    o = o[p]
                elif isinstance(o, list) and p.isdigit() and (int(p) < len(o)):
                    o = o[int(p)]
                else:
                    return NONE
            return o
        if n == "and_then":
            return NONE if o is NONE else f(o)
        if n == "map" and (not isinstance(o, (list, range))):
            return NONE if o is NONE else f(o)
        if n == "map_or":
            return a[0] if o is NONE else f(o)
        if n == "then":
            return f() if T(o) else NONE
        if n == "then_some":
            return a[0] if T(o) else NONE
        if n in ("len", "count"):
            return len(o)
        if n == "chars":
            return list(o)
        if n == "rev":
            return list(reversed(o))
        if n == "is_empty":
            return len(o) == 0
        if n == "trim":
            return o.strip()
        if n == "trim_start_matches":
            while a[0] and o.startswith(a[0]):
                o = o[len(a[0]) :]
            return o
        if n == "trim_end_matches":
            while a[0] and o.endswith(a[0]):
                o = o[: -len(a[0])]
            return o
        if n == "strip_suffix":
            return o[: -len(a[0])] if o.endswith(a[0]) else NONE
        if n == "rsplit_once":
            x = o.rpartition(a[0])
            return (x[0], x[2]) if x[1] else NONE
        if n == "or":
            return a[0] if o is NONE else o
        if n == "or_else":
            return f() if o is NONE else o
        if n == "retain":
            o[:] = [x for x in o if T(f(x))]
            return ()
        if n == "for_each":
            [f(x) for x in o]
            return ()
        if n in ("sort", "sort_unstable"):
            o.sort()
            return ()
        if n == "dedup":
            return ()
        if n == "windows":
            return [o[i : i + a[0]] for i in range(len(o) - a[0] + 1)]
        if n == "lines":
            return o.split("\n")
        if n == "to_lowercase":
            return o.lower()
        if n == "to_uppercase":
            return o.upper()
        if n == "repeat":
            return o * a[0]
        if n == "replace":
            return o.replace(a[0], a[1])
        if n == "starts_with":
            return o.startswith(a[0])
        if n == "ends_with":
            return o.endswith(a[0])
        if n in ("contains", "contains_key"):
            return a[0] in o
        if n == "strip_prefix":
            return o[len(a[0]) :] if o.startswith(a[0]) else NONE
        if n == "split":
            return o.split(a[0])
        if n == "split_once":
            x = o.partition(a[0])
            return (x[0], x[2]) if x[1] else NONE
        if n == "find" and isinstance(o, str):
            i = o.find(a[0])
            return i if i >= 0 else NONE
        if n == "push_str":
            return UNKNOWN
        if n == "push":
            o.append(a[0])
            return ()
        if n == "extend":
            o.extend(a[0]) if isinstance(o, list) else o.update(a[0])
            return ()
        if n == "insert":
            if isinstance(o, dict):
                o[a[0]] = a[1]
            elif len(a) == 1:
                h = a[0] not in o
                if h:
                    o.append(a[0])
                return h
            else:
                o.insert(*a)
            return NONE
        if n == "remove":
            if isinstance(o, dict):
                return o.pop(a[0], NONE)
            return o.pop(a[0])
        if n == "keys":
            return list(o.keys())
        if n == "values":
            return list(o.values())
        L = list(o) if isinstance(o, (range, list, tuple)) else o
        if n == "map":
            return [f(x) for x in L]
        if n == "filter":
            return [x for x in L if T(f(x))]
        if n == "filter_map":
            return [y for y in (f(x) for x in L) if y is not NONE]
        if n == "flat_map":
            return [
                z for x in L for z in (lambda y: y if isinstance(y, (list, tuple)) else [])(f(x))
            ]
        if n == "flatten":
            return [z for x in L for z in (x if isinstance(x, list) else [] if x is NONE else [x])]
        if n == "any":
            r = [f(x) for x in L]
            return True if any((T(x) for x in r)) else UNKNOWN if UNKNOWN in r else False
        if n == "all":
            return all((T(f(x)) for x in L))
        if n == "find":
            return next((x for x in L if T(f(x))), NONE)
        if n == "position":
            return next((i for i, x in enumerate(L) if T(f(x))), NONE)
        if n == "enumerate":
            return list(enumerate(L))
        if n == "zip":
            return list(zip(L, a[0]))
        if n == "chain":
            return L + list(a[0])
        if n == "skip":
            return L[a[0] :]
        if n == "take":
            return L[: a[0]]
        if n == "step_by":
            return L[:: a[0]]
        if n == "first":
            return L[0] if L else NONE
        if n == "last":
            return L[-1] if L else NONE
        if n == "next":
            return L[0] if L else NONE
        if n == "join":
            return a[0].join(L)
        if n == "concat":
            return "".join(L)
        if n == "sum":
            return sum(L)
        if n in ("max", "min") and (not a):
            return {"max": max, "min": min}[n](L) if L else NONE
        if n == "is_boolean":
            return isinstance(o, bool)
        if n in ("entry", "as_millis"):
            return UNKNOWN
        return UNKNOWN
