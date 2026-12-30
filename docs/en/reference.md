# alang Language Reference (1.0)

This document defines alang's complete syntax, type system and standard library. To learn the language step by step, read [the Guide](guide.md).

## 1. Lexical structure

### Source files
Source files are UTF-8 encoded and use the `.al` extension.

### Comments
- `// ...` to the end of the line
- `/* ... */` block comment (does not nest)

### Identifiers
Start with a letter or `_`, followed by letters, digits or `_`. Unicode letters are allowed. A lone `_` means "ignore".

### Keywords
```text
fn let var const struct enum impl import return if else while for in
break continue match true false inout trait
```
`self` and `Self` are not keywords, but they have a special meaning in methods and traits.

### Literals
| Kind | Examples |
|---|---|
| Integer | `0`, `42`, `1_000_000` |
| Float | `3.14`, `0.5`, `1e9`, `2.5E-3` |
| Boolean | `true`, `false` |
| String | `"hello"`, `"line\n"`, `"value: {x}"` |

String escapes: `\n` `\t` `\r` `\0` `\\` `\"`. Inside a string, `{expr}` interpolates the value of the expression; write `{{` and `}}` for literal braces. An interpolated expression may not contain quotation marks.

## 2. Types

| Type | Description | C representation |
|---|---|---|
| `int` | 64-bit signed integer | `int64_t` |
| `float` | IEEE-754 64-bit | `double` |
| `bool` | `true` / `false` | `bool` |
| `str` | immutable UTF-8 text (reference counted) | |
| `[T]` | growable array (reference counted, copy-on-write) | |
| `Name`, `Name<T, ...>` | user-defined struct or enum | |
| `fn(A, B) -> R`, `fn(A)` | function value (a closure or a named function; the environment is reference counted) | |

All types have **value semantics**: assignment, parameter passing and returning logically copy. There are no implicit conversions.

**Equality (`==`, `!=`)** is defined for every type and compares structurally. Function types can't be compared. **Ordering (`<`, `<=`, `>`, `>=`)** is defined for `int`, `float`, `str` and types that implement the `Ord` trait; on user types `a < b` means `a.cmp(b) < 0`.

**String conversion:** every value can be printed with `print`, `to_str` and string interpolation. Structs print as `Name { field: value }`, enums as `Variant(value)` and arrays as `[a, b]`; nested strings are quoted. Types that implement the `Show` trait are displayed with their `show()` method (in nested values too).

## 3. Items (top level)

```text
import "path/file.al";
const NAME: type = literal;
struct Name<T, ...> { field: type, ... }
enum Name<T, ...> { Variant, Variant(type, ...), ... }
impl<T, ...> Name<T, ...> { fn ... }
trait Name { fn method(self, ...) -> type; fn default_method(self) { ... } ... }
impl<T: Bound, ...> Trait for Type { fn ... }
fn name<T: Bound + Bound, ...>(param: type, inout param: type, ...) -> return_type { ... }
```

- **import:** the path is relative to the importing file's folder. Each file is loaded once; all names share one namespace.
- **const:** the type must be `int`, `float`, `bool` or `str`. The value must be a literal (a leading minus sign is allowed).
- **struct:** fields are comma-separated; a trailing comma is optional. A struct may not contain itself by value, directly or indirectly (infinite size); use `[T]` instead.
- **enum:** variants may carry values. Recursive enums go through arrays: `enum Tree { Leaf(int), Node([Tree]) }`.
- **impl:** attaches methods to a type. The first parameter may be `self` or `inout self`. Functions without `self` are static and called as `Type::name(...)`. You can add an `impl` to any type, including prelude types and the built-in types (`int`, `float`, `bool`, `str`, `[T]`). A type can't have two methods with the same name, and you can't define a method with the same name as a built-in method.
- **trait:** a set of method signatures. Methods ending in `;` are required; methods with a body are defaults. `Self` stands for the implementing type. Trait methods without `self` are static and are called as `T::method()` in generic code.
- **impl Trait for Type:** every required method must be provided, with exactly the trait's signature; methods not in the trait can't be added. A trait can be implemented at most once per type head (`Box`, `int`, `[]` ...). Conditional impls such as `impl<T: Show> Show for Box<T>` are allowed.
- **fn:** without a return type the function returns nothing. A function returning a value must `return` on every path, but `panic(...)`, `exit(...)` and a `while true` loop without `break` also count as ending a path.
- **main:** takes no parameters; its return type is either absent or `int` (used as the exit code).

User definitions may override prelude functions (for example `min` and `max`).

## 4. Statements

```text
let name = expr;               let name: type = expr;
var name = expr;               var name: type = expr;
place = expr;                  place += expr;   (-= *= /= %=)
expr;
return;                        return expr;
if cond { ... } else if cond { ... } else { ... }
while cond { ... }
for name in start..end { ... }          (end excluded)
for name in array { ... }
break;                         continue;
match expr { pattern => body, ... }
```

- **No shadowing:** a new variable cannot have the same name as a visible one (sibling blocks may reuse names).
- **Place:** a variable, a field access or an array element chain, such as `a`, `p.x`, `grid[i][j]` or `k.list[0].name`. The root variable must be declared with `var` or be an `inout` parameter.
- **for … in array:** the loop variable is an immutable copy of the element. Modifying the array during the loop is safe, because the loop iterates over the array as it was at the start.
- **Conditions** must be `bool`.
- **match arms:** `pattern => { block }` or `pattern => single_statement,`. Arms are tried from top to bottom, and the first match runs.

## 5. Patterns

| Pattern | Matches | Binds |
|---|---|---|
| `_` | anything | – |
| `name` | anything (when `name` is not a variant of the matched enum) | `name` |
| `42`, `-3` | an equal integer | – |
| `"text"` | an equal string | – |
| `true`, `false` | an equal bool | – |
| `V`, `E::V` | a variant without data | – |
| `V(p1, ..., pn)` | the variant and all sub-patterns | whatever the sub-patterns bind |
| `p1 \| p2 \| ...` | any of them | (may not bind) |

**Exhaustiveness:** a `match` must either have a catch-all arm (`_` or `name`) or cover every variant (for enums) or both values (for bool). An arm whose sub-patterns aren't catch-alls (such as `Some(0)`) does not count as covering that variant completely.

## 6. Expressions and precedence

From highest to lowest precedence. All binary operators are left-associative.

| Level | Operators |
|---|---|
| 1 | `e.field`, `e.method(...)`, `e[i]`, `e?`, `f(...)` |
| 2 | `-x`, `!x` |
| 3 | `*` `/` `%` |
| 4 | `+` `-` |
| 5 | `<` `<=` `>` `>=` |
| 6 | `==` `!=` |
| 7 | `&&` (short-circuit) |
| 8 | `\|\|` (short-circuit) |

Operator types:

| Operator | Types | Result |
|---|---|---|
| `+` | int, float, str (concatenation), `[T]` (concatenation) | same type |
| `- * /` | int, float | same type |
| `%` | int, float | same type |
| `< <= > >=` | int, float, str | bool |
| `== !=` | two values of the same type | bool |
| `&& \|\| !` | bool | bool |

int overflow, division by zero and `-INT_MIN` panic. float arithmetic follows IEEE rules (`1.0 / 0.0` is `inf`).

**Constructing values:**
- Struct: `Name { field: expr, ... }`. Every field must be given exactly once. In the head of `if`, `while`, `for` and `match`, wrap struct literals in parentheses.
- Array: `[a, b, c]`. The type of an empty `[]` must be inferable from context (an annotation, a parameter type and so on).
- Variant: `E::V`, `E::V(x)`, or simply `V`, `V(x)` when the name belongs to a single enum.

- Closure: `fn(x: int, y) -> type { ... }` or `fn(x) => expr`. Parameter types may be left out when they can be inferred from the expected function type. If the return type is left out, it's inferred from the first `return` or from the `=>` expression. Variables from the surrounding scope are captured **by copy** and can't be changed inside the closure.
- Function values: named functions (`f`) and methods (`Type::m`) written without parentheses are values. A generic function can be used as a value when the expected function type is fully known (`let f: fn(int) -> int = id;`).

**Calls:** `f(a, &b)`: pass `&place` to `inout` parameters. Methods are called as `x.m(...)`; for methods taking `inout self`, the receiver must be a mutable place and no `&` is written. A value of function type is called as `f(x)`, `arr[i](x)`, `g()(x)`, or, for a field, `obj.field(x)`.

**Evaluation order:** arguments and operands are evaluated from left to right.

**The `?` operator:** on an `Option<T>`, returns `None` from the function if the value is `None`; otherwise yields the `T`. On a `Result<T, E>`, returns `Err(e)` on error. The function's return type must be of the same family (for Result, with the same error type `E`).

## 7. Generics

- Type parameters are written in `<...>`: `fn f<T>`, `struct S<T>`, `enum E<T>`, `impl<T> S<T>`.
- Type arguments are never written at call sites. They're **inferred** from the argument types and from the expected type (an annotation, a parameter type or the return type). If they can't be inferred, the compiler asks for an annotation.
- Type parameters can have trait bounds: `fn f<T: Ord + Show>`, `impl<T: Show> Show for Box<T>`. Struct and enum parameters take no bounds.
- Generic bodies are checked twice: first **abstractly** (type parameters are treated as unknown types; only the methods their bounds provide and the operations valid on every type can be used: `==`, `!=`, `print`, `to_str`, `hash`, interpolation), then for each concrete combination of types. A separate copy is produced for each combination (monomorphization), so there is no runtime cost.
- At the call site, the compiler checks that the concrete types satisfy the bounds.

## 8. inout and exclusivity

- An `inout p: T` parameter accesses the caller's variable for the duration of the call. The call must pass `&place`.
- Parameters that aren't `inout` are immutable.
- **Exclusivity rule:** the same root variable may not appear in more than one `inout` argument of a call (`f(&a, &a)`, `f(&a.x, &a.y)` and `a.method(&a.field)` are errors).
- The other (non-inout) arguments of the same call see the value from **before** the modification.

## 9. Memory model

- `str` and `[T]` live on the heap and are reference counted. Copying increments a count; mutating shared data copies it first (copy-on-write).
- Every value is released when its last owner goes out of scope (end of block, `return`, `break`, `continue`). There is no garbage collector.
- References can't be stored, so dangling references and use-after-free can't happen.
- Closures store copies of the values they capture in a reference-counted environment; they never hold references.
- Since reference cycles can't be created, reference counting never leaks.

## 10. Runtime errors (panics)

A panic writes `panik: <message>` to stderr and exits with code **101**. Causes:

- int overflow (`+ - * /`, unary `-`, `abs`), division or modulo by zero
- array index out of bounds, invalid `slice`/`substr` range, `pop` on an empty array
- `unwrap`/`expect` on `None` or `Err`
- a failing `assert`, or a call to `panic(message)`
- `to_int` on a float that doesn't fit in an int
- `split` with an empty separator (`s.split("")`; use `chars()` for characters)
- out of memory

## 11. Standard library

### Built-in functions

| Signature | Description |
|---|---|
| `print(x: any)` | prints the value followed by a newline |
| `write(x: any)` | prints without a newline |
| `to_str(x: any) -> str` | converts a value to a string |
| `to_int(x: int\|float) -> int` | truncates floats |
| `to_float(x: int\|float) -> float` | |
| `parse_int(s: str) -> Option<int>` | `"42"` → `Some(42)`; `None` if invalid |
| `parse_float(s: str) -> Option<float>` | |
| `read_line() -> Option<str>` | reads one line from stdin (without the newline); `None` at end of input |
| `args() -> [str]` | command-line arguments (excluding the program name) |
| `read_file(path: str) -> Result<str, str>` | |
| `write_file(path: str, content: str) -> Result<int, str>` | returns the number of bytes written |
| `panic(message: str)` | stops the program with a panic |
| `assert(cond: bool)`, `assert(cond: bool, message: str)` | |
| `exit(code: int)` | ends the program |
| `abs(x: int\|float)` | absolute value |
| `sqrt`, `floor`, `ceil`, `round` `(x: float) -> float` | |
| `pow(base: float, exp: float) -> float` | |
| `rand(a: int, b: int) -> int` | random integer between a and b (inclusive) |
| `clock_ms() -> int` | Unix time in milliseconds |
| `min<T: Ord>(a: T, b: T) -> T`, `max<T: Ord>(a: T, b: T) -> T` | prelude |
| `hash(x: any) -> int` | structural hash; equal values have equal hashes |
| `repr(x: any) -> str` | debug representation (strings are quoted) |

### str methods

Methods use byte positions; `chars()` splits into UTF-8 characters. Case conversion applies only to ASCII letters.

| Method | Result |
|---|---|
| `len()` | `int` (bytes) |
| `substr(i, j)` | `str`: the range [i, j) |
| `contains(s)`, `starts_with(s)`, `ends_with(s)` | `bool` |
| `find(s)` | `Option<int>`: first occurrence |
| `split(sep)` | `[str]` (panics if sep is empty) |
| `chars()` | `[str]`: UTF-8 characters |
| `trim()` | `str`: leading and trailing whitespace removed |
| `upper()`, `lower()` | `str` |
| `replace(old, new)` | `str`: every occurrence replaced |
| `repeat(n)` | `str` |

### [T] methods

Methods marked `*` modify the array, so the receiver must be a variable declared with `var` (or an `inout` parameter).

| Method | Result |
|---|---|
| `len()` | `int` |
| `push(x)`* | appends |
| `pop()`* | `T`: removes the last element |
| `insert(i, x)`* | inserts at position i |
| `remove(i)`* | `T`: removes the element at position i |
| `clear()`* | removes all elements |
| `reverse()`* | reverses the order |
| `sort()`* | sorts in ascending order (`T: Ord`) |
| `sort_by(cmp)`* | stable sort; `a` comes first when `cmp(a, b) < 0` |
| `slice(i, j)` | `[T]`: a copy of the range [i, j) |
| `contains(x)` | `bool` |
| `index_of(x)` | `Option<int>` |
| `join(sep)` | `str` (only `[str]`) |
| `map(f: fn(T) -> U)` | `[U]` |
| `filter(f: fn(T) -> bool)` | `[T]` |
| `fold(init: A, f: fn(A, T) -> A)` | `A` |
| `each(f: fn(T))` | calls `f` for each element |
| `any(f)`, `all(f)` | `bool` |
| `count(f)` | `int` |
| `find(f)` | `Option<T>` |
| `position(f)` | `Option<int>` |

The methods that take closures are written in alang in the prelude (`impl<T> [T]`).

### Traits: Ord and Show

| Trait | Method | Implemented by |
|---|---|---|
| `Ord` | `fn cmp(self, other: Self) -> int` (negative: less, 0: equal, positive: greater) | `int`, `float`, `str` |
| `Show` | `fn show(self) -> str` | (can't be implemented for `int`, `float`, `bool` or `str`) |

### Option&lt;T&gt;

`enum Option<T> { Some(T), None }`

`is_some()`, `is_none()`, `unwrap()`, `expect(message)`, `unwrap_or(default)`

### Result&lt;T, E&gt;

`enum Result<T, E> { Ok(T), Err(E) }`

`is_ok()`, `is_err()`, `unwrap()`, `unwrap_err()`, `expect(message)`, `unwrap_or(default)`, `ok() -> Option<T>`

### Map&lt;K, V&gt;

An open-addressing hash table. Keys can be of any type (hashed structurally with `hash()`). Insert, lookup and remove are O(1) on average. `keys()`/`values()` return insertion order; `remove` moves the last entry into the removed entry's place.

| Method | Result |
|---|---|
| `Map::new()` | empty map (needs a type annotation) |
| `len()`, `is_empty()` | `int`, `bool` |
| `has(k)` | `bool` |
| `get(k)` | `Option<V>` |
| `get_or(k, default)` | `V` |
| `set(k, v)`* | inserts or updates |
| `remove(k)`* | `Option<V>`: the removed value |
| `clear()`* | removes everything |
| `keys()` | `[K]` |
| `values()` | `[V]` |

Printed as `{"a": 1, "b": 2}`.

### Set&lt;T&gt;

A collection of unique elements (built on `Map<T, bool>`). Printed as `{1, 2}`.

| Method | Result |
|---|---|
| `Set::new()` | empty set (needs a type annotation) |
| `Set::from(xs: [T])` | set from an array |
| `len()` | `int` |
| `has(x)` | `bool` |
| `add(x)`* | inserts |
| `remove(x)`* | `bool`: whether the element was there |
| `items()` | `[T]` |

## 12. Command line

```text
alang run <file.al> [args...]    compile and run
alang build <file.al> [-o out]   produce an executable (on Windows, .exe is added to an output without extension)
alang check <file.al>            check only
alang emit-c <file.al>           print the generated C code
alang interp <file.al> [args...] run with the interpreter, no C compiler (same output as `run`)
alang lsp                        language server (LSP over stdin/stdout): diagnostics, hover, go to definition, symbols, completion
alang version
```

Environment variables: `CC` (the C compiler, e.g. `clang` or `zig cc`; if unset, `cc`, `gcc` and `clang` are tried in order) and `ALANG_CFLAGS` (extra C compiler flags).

Compiler exit codes: `0` success, `1` compile error, `2` usage error. `run` returns the program's own exit code.

## 13. Known limitations (1.0)

- Closures capture values by copy; captured values can't be changed inside the closure.
- Traits take no generic parameters; there are no supertraits and no dynamic dispatch (`dyn`). Use an enum to keep different types in one array.
- A trait can be implemented only once per type head (`impl Show for Box<int>` and `impl Show for Box<str>` can't both exist).
- A generic function can be used as a value only when its type parameters can be inferred from the expected type (calls like `xs.map(id)` need an annotation, because the result type is unknown).
- `match` and `if` are statements, not expressions (they don't produce a value).
- There is one integer type (`int`, 64-bit) and one floating-point type (`float`, 64-bit).
- Strings are indexed by byte; `upper`/`lower` only convert ASCII letters.
- There is no concurrency (thread) support.
- Modules don't have separate namespaces.
- Compiler messages are in Turkish.
