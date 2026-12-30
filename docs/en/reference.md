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
fn let var const struct enum impl import return if else while loop for in pub
break continue match true false inout trait extern
```
`self` and `Self` are not keywords, but they have a special meaning in methods and traits. `dyn` likewise only has a special meaning in type position (`dyn Trait`).

### Literals
| Kind | Examples |
|---|---|
| Integer | `0`, `42`, `1_000_000`, `0xff` (hex), `0o17` (octal), `0b1010` (binary) |
| Float | `3.14`, `0.5`, `1e9`, `2.5E-3` |
| Boolean | `true`, `false` |
| String | `"hello"`, `"line\n"`, `"value: {x}"` |

String escapes: `\n` `\t` `\r` `\0` `\\` `\"`, `\xHH` (a byte up to `7F`) and `\u{H...}` (a Unicode code point, written as UTF-8). Inside a string, `{expr}` interpolates the value of the expression; write `{{` and `}}` for literal braces. The interpolated expression may contain string literals: `"{name.replace("a", "b")}"`. A format spec may follow the expression after `:`: `[[fill]align][+][0][width][.precision][kind]`; align is `<` `>` `^`, kind is `x` `X` `b` `o` (integers only), precision is for `float` only (at most 17). Examples: `{x:.2}`, `{n:5}`, `{s:<10}`, `{n:08}`, `{n:x}`, `{s:*^9}`. Without an explicit align, numbers align right and everything else left; `0` pads with zeros after the sign.

## 2. Types

| Type | Description | C representation |
|---|---|---|
| `int` (`i64`) | 64-bit signed integer | `int64_t` |
| `i8`, `i16`, `i32` | 8/16/32-bit signed integer | `int8_t` ... |
| `u8`, `u16`, `u32`, `u64` | 8/16/32/64-bit unsigned integer | `uint8_t` ... |
| `float` | IEEE-754 64-bit | `double` |
| `bool` | `true` / `false` | `bool` |
| `str` | immutable UTF-8 text (reference counted) | |
| `[T]` | growable array (reference counted, copy-on-write) | |
| `(A, B, ...)` | tuple (2–8 elements); elements `t.0`, `t.1`, ... | |
| `Name`, `Name<T, ...>` | user-defined struct or enum | |
| `fn(A, B) -> R`, `fn(A)` | function value (a closure or a named function; the environment is reference counted) | |
| `dyn Trait` | trait object: a value of any type that implements `Trait` (boxed, reference counted; methods are called through a virtual table) | |

All types have **value semantics**: assignment, parameter passing and returning logically copy. There are no implicit conversions.

**Equality (`==`, `!=`)** is defined for every type and compares structurally; the one exception is `Map` and `Set`, which are equal when they have the same keys (elements) and equal values, regardless of insertion order (also when nested). Function types can't be compared. **Ordering (`<`, `<=`, `>`, `>=`)** is defined for `int`, `float`, `str` and types that implement the `Ord` trait; on user types `a < b` means `a.cmp(b) < 0`. **Arithmetic operators** can be defined for user types with the `Add`, `Sub`, `Mul`, `Div`, `Rem` and `Neg` traits (`a + b` → `a.add(b)`).

**String conversion:** every value can be printed with `print`, `to_str` and string interpolation. Structs print as `Name { field: value }`, enums as `Variant(value)` and arrays as `[a, b]`; nested strings are quoted. Types that implement the `Show` trait are displayed with their `show()` method (in nested values too).

## 3. Items (top level)

```text
import "path/file.al";   import "std/net";   import "package";   import "package/file.al";   import "path" as name;
[pub] const NAME: type = literal;     (pub can also go before fn, struct, enum, trait and impl methods)
struct Name<T, ...> { [pub] field: type, ... }
enum Name<T, ...> { Variant, Variant(type, ...), ... }
impl<T, ...> Name<T, ...> { fn ... }
trait Name<T, ...>: SuperTrait + ... { fn method(self, ...) -> type; fn default_method(self) { ... } ... }
impl<T: Bound, ...> Trait for Type { fn ... }
fn name<T: Bound + Bound, ...>(param: type, inout param: type, ...) -> return_type [where T: Bound, ...] { ... }
extern fn name(param: type, ...) -> return_type;
extern include "file.c";   extern object "file.c" "flags";   extern lib "name";
```

- **import:** a path ending in `.al` is relative to the importing file's folder. `std/name` loads a standard library module (section 11). A bare name loads the `lib.al` of a project dependency, and `package/file.al` another file of it (section 13). Each file is loaded once. The names of files imported without `as` share one namespace. `import "..." as name;` keeps the module in its own namespace: its names are reached as `name::f()`, `name::Type`, `name::Type::method()`, `name::Variant`, `name::Enum::Variant`, `name::Trait` and `name::CONST` (in types, expressions and patterns) and aren't visible without the prefix. A module name starts with a lowercase letter and can be used once per file. Printed values don't show the module prefix.
- **pub:** `fn`, `struct`, `enum`, `trait`, `const` and inherent `impl` methods are private by default: they can only be used in the file that defines them. Those marked `pub` can be used from every file. The variants of a `pub` enum are visible too; struct fields need their own `pub` (`pub struct A { pub x: int, y: int }`). Private fields can't be read or assigned in another file, and the struct can't be built there with a literal (`A { ... }`). The fields of prelude types (`Map`, `Set`, `Task`, `Chan`) are internal. `pub` isn't written on `impl Trait for Type` methods or on `impl` blocks themselves; trait methods are as visible as their trait. The prelude's definitions are visible everywhere. `extern fn` declarations can be called from anywhere.
- **extern:** declares a C function and the C code it comes from (section 14).
- **const:** the type must be an integer type, `float`, `bool` or `str`. The value must be a literal (a leading minus sign is allowed).
- **struct:** fields are comma-separated; a trailing comma is optional. A type may contain itself by value as long as the cycle goes through an enum (`struct Node { next: Option<Node> }`); cycles made only of structs would have infinite size and are an error.
- **enum:** variants may carry values. Enums may be recursive: `enum Tree { Leaf, Node(Tree, int, Tree) }`, `enum List<T> { Nil, Cons(T, List<T>) }`.
- **impl:** attaches methods to a type. The first parameter may be `self` or `inout self`. Functions without `self` are static and called as `Type::name(...)`. You can add an `impl` to any type, including prelude types and the built-in types (`int`, `float`, `bool`, `str`, `[T]`). A type can't have two methods with the same name, and you can't define a method with the same name as a built-in method.
- **trait:** a set of method signatures. Methods ending in `;` are required; methods with a body are defaults. `Self` stands for the implementing type. Trait methods without `self` are static and are called as `T::method()` in generic code. `trait A: B + C` declares supertraits: every type implementing `A` must also implement `B` and `C`, and a `T: A` bound gives access to the methods of `B` and `C` too. Supertraits cannot form a cycle.
- **Generic trait:** `trait Name<T>` acts as a separate trait for each concrete argument list (`Name<int>`, `Name<str>`); a type can implement the same generic trait several times with different arguments. Which of the same-named methods is called is picked by the argument types, then by the expected result type; if neither decides, it is an error. Arguments must be written in bounds, in `dyn`, in the `impl` header and in supertraits. In an `impl` header they may contain the impl's type parameters (`impl<T> Name<T> for Box<T>`); such an impl applies to every type that fits. In bounds they may contain the function's (or impl's) type parameters (`fn f<T, K: Name<T>>`); at a call these parameters are inferred from the trait the type implements, which must be unique (otherwise the expected result type decides). In `dyn` they must be concrete types.
- **dyn Trait:** where the expected type is `dyn T`, a value whose type implements `T` is converted to `dyn T` automatically. Through a `dyn T` you can call the methods of `T` and its supertraits that take (non-`inout`) `self` and don't mention `Self` anywhere else in their signature. `==` is true when the real types and the values are equal; printing and `hash` defer to the real type. `dyn T` satisfies a generic `U: T` bound.
- **impl Trait for Type:** every required method must be provided, with exactly the trait's signature; methods not in the trait can't be added. A trait can be implemented at most once per type head (`Box`, `int`, `[]` ...). Conditional impls such as `impl<T: Show> Show for Box<T>` are allowed.
- **fn:** without a return type the function returns nothing. A function returning a value must `return` on every path, but `panic(...)`, `exit(...)` and a `while true` loop without `break` also count as ending a path.
- **main:** takes no parameters; its return type is either absent or `int` (used as the exit code).

User definitions may override prelude functions (for example `min` and `max`); this only affects user code, and the prelude's own methods (e.g. `chunks`) keep using their own definitions. Types and traits cannot reuse the name of a prelude type or trait.

## 4. Statements

```text
let name = expr;               let name: type = expr;
var name = expr;               var name: type = expr;
place = expr;                  place += expr;   (-= *= /= %=)
expr;
return;                        return expr;
if cond { ... } else if cond { ... } else { ... }
if let pattern = expr { ... } else { ... }     while let pattern = expr { ... }
while cond { ... }
loop { ... }                  (same as while true)
for name in start..end { ... }          (end excluded)
for name in start..=end { ... }         (end included)
for name in array { ... }               (on .items() for Map and Set)
for name in iterator { ... }            (a type with next(inout self) -> Option<T>)
break;                         continue;
'label: for ... { break 'label; continue 'label; }
match expr { pattern => body, pattern if cond => body, ... }
let Pattern(names) = expr else { ... };
```

- **No shadowing:** a new variable cannot have the same name as a visible one (sibling blocks may reuse names).
- **Place:** a variable, a field access or an array element chain, such as `a`, `p.x`, `grid[i][j]` or `k.list[0].name`. The root variable must be declared with `var` or be an `inout` parameter.
- **for … in array:** the loop variable is an immutable copy of the element. Modifying the array during the loop is safe, because the loop iterates over the array as it was at the start.
- **for … in iterator:** when `e` is not an array, `for x in e` means `{ var it = e; while let Some(x) = it.next() { ... } }`; if `e` is a type parameter it needs an `Iterator<T>` bound.
- **Conditions** must be `bool`.
- **Labeled loops:** `'name:` may only precede `while`, `loop` and `for`. `break 'name` and `continue 'name` apply to the enclosing loop with that name; nested loops can't reuse a label, and closures can't see outer labels.
- **match arms:** `pattern => { block }` or `pattern => single_statement,`. Arms are tried from top to bottom, and the first match runs.
- **Semicolons:** simple statements end with `;`; after the last statement of a block it may be left out (`if ok { print(1) }`).
- **let-else:** `let Some(x) = expr else { ... };` binds the pattern's names for the rest of the block if the value matches the variant pattern; otherwise the `else` block runs, which must end with `return`, `break`, `continue`, `panic(...)` or `exit(...)`.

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
| `(p1, ..., pn)` | the tuple and all sub-patterns | whatever the sub-patterns bind |
| `p1 \| p2 \| ...` | any of them | (may not bind) |
| `a..=b`, `a..b` | an integer (`int`, `i8`…`u64`) with `a ≤ x ≤ b` / `a ≤ x < b`; bounds are literal numbers | – |
| `[p1, ..., pn]` | an array of exactly `n` elements and all sub-patterns | whatever the sub-patterns bind |
| `[p1, .., pk]`, `[p1, ..name]`, `[..name, pk]` | an array with at least that many elements; `..` skips the elements in between (at most once) | whatever the sub-patterns bind; `..name` binds the skipped elements as a new `[T]` |

**Exhaustiveness:** a `match` must cover every possible value. The compiler checks patterns in depth: `(true, _)` and `(false, _)` fully cover a `(bool, bool)` value; `Some(Circle(_))`, `Some(Square(_))`, `Some(Empty)` and `None` fully cover an `Option<Shape>`. Integer and string patterns don't form a finite set; they need a catch-all arm (`_` or `name`). Array patterns are checked by length: `[]` and `[first, ..rest]` fully cover an array; `[]` and `[x]` don't (`missing: [_, _, ..]`). When a case is missing, the error shows an example: `missing: Some(None)`. Writing an arm after one that catches every value (`_` or an unguarded name) is an error (`this arm can never be chosen`). A pattern name that starts with an uppercase letter and closely resembles a variant of the matched enum is treated as a typo (`'Redd' is not a variant of type 'Color'; did you mean 'Red'?`).

**Guards:** an arm `pattern if cond => body` is chosen when the pattern matches and the `bool` condition is true; the condition may use the names the pattern binds. If it is false, the following arms are tried. Guarded arms don't count towards exhaustiveness. An empty range (`5..=1`) is a compile error.

## 6. Expressions and precedence

From highest to lowest precedence. All binary operators are left-associative.

| Level | Operators |
|---|---|
| 1 | `e.field`, `e.method(...)`, `e[i]`, `e?`, `f(...)` |
| 2 | `-x`, `!x` |
| 3 | `*` `/` `%` |
| 4 | `+` `-` |
| 5 | `<<` `>>` |
| 6 | `&` |
| 7 | `^` |
| 8 | `\|` |
| 9 | `<` `<=` `>` `>=` |
| 10 | `==` `!=` |
| 11 | `&&` (short-circuit) |
| 12 | `\|\|` (short-circuit) |

Operator types:

| Operator | Types | Result |
|---|---|---|
| `+` | int, float, str (concatenation), `[T]` (concatenation) | same type |
| `- * /` | int, float | same type |
| `%` | int, float | same type |
| `< <= > >=` | int, float, str | bool |
| `== !=` | two values of the same type | bool |
| `&& \|\| !` | bool | bool |
| `& \| ^` | integers (bitwise), bool (not short-circuit) | same type |
| `<< >>` | integers (right side `int` or the same type) | left side's type |
| `!x` | integers (bitwise complement) | same type |

`>>` keeps the sign (arithmetic shift); `<<` doesn't check for overflow (bits shifted out are dropped). A shift amount outside 0–63 panics. Compound assignments: `+= -= *= /= %= &= |= ^=`.

Integer overflow, division by zero and `-INT_MIN` panic; going below zero in an unsigned type is overflow too, and `-x` on one is a compile error. Different integer types don't mix in one operation. An untyped integer literal adapts to the expected type or to the other operand's type (`let b: u8 = 200;`, `b + 1`); a literal that doesn't fit is a compile error. Shift amounts are limited by the type's bit width. float arithmetic follows IEEE rules (`1.0 / 0.0` is `inf`).

**Constructing values:**
- Struct: `Name { field: expr, ... }`. Every field must be given exactly once. A bare `field` means `field: field`. A trailing `..base` (an expression of the same type, evaluated once) copies the fields not given from the base: `Name { x: 1, ..old }`. In the head of `if`, `while`, `for` and `match`, wrap struct literals in parentheses.
- Array: `[a, b, c]`. The type of an empty `[]` must be inferable from context (an annotation, a parameter type and so on).
- Variant: `E::V`, `E::V(x)`, or simply `V`, `V(x)` when the name belongs to a single enum.

- `if` / `match` / block expressions: `if c { a } else { b }`, `match x { p => a, ... }`, `{ stmts; value }`. The last statement of each branch, an expression without a trailing `;`, is the branch's value. All value-producing branches must have the same type; a branch may instead leave with `return`, `break`, `continue`, `panic(...)` or `exit(...)`. An `if` used as a value needs an `else`. At the start of a statement, `if` and `match` are statements.
- Closure: `fn(x: int, y) -> type { ... }` or `fn(x) => expr`. Parameter types may be left out when they can be inferred from the expected function type. If a block body's last line is an expression without a semicolon, it is the closure's value. If the return type is left out, it's inferred from the first `return`, from that last expression or from the `=>` expression. Variables from the surrounding scope are captured **by copy** and can't be changed inside the closure.
- Function values: named functions (`f`) and methods (`Type::m`) written without parentheses are values. A generic function can be used as a value when the expected function type is fully known (`let f: fn(int) -> int = id;`).

**Calls:** `f(a, &b)`: pass `&place` to `inout` parameters. Methods are called as `x.m(...)`; for methods taking `inout self`, the receiver must be a mutable place and no `&` is written. A value of function type is called as `f(x)`, `arr[i](x)`, `g()(x)`, or, for a field, `obj.field(x)`.

**Evaluation order:** arguments and operands are evaluated from left to right.

**The `?` operator:** on an `Option<T>`, returns `None` from the function if the value is `None`; otherwise yields the `T`. On a `Result<T, E>`, returns `Err(e)` on error. The function's return type must be of the same family (for Result, with the same error type `E`).

## 7. Generics

- Type parameters are written in `<...>`: `fn f<T>`, `struct S<T>`, `enum E<T>`, `impl<T> S<T>`.
- Type arguments are never written at call sites. They're **inferred** from the argument types and from the expected type (an annotation, a parameter type or the return type). If they can't be inferred, the compiler asks for an annotation.
- Type parameters can have trait bounds: `fn f<T: Ord + Show>`, `impl<T: Show> Show for Box<T>`. Bounds can also be written in a `where` clause after the return type (after the header in an impl) and before the body: `fn f<T>(x: T) -> T where T: Ord + Show { ... }`; they merge with those inside `<...>`, and a trailing comma is allowed. `where` is a contextual word, not reserved. Writing `impl A + B` as a parameter type adds an unnamed type parameter `T: A + B`; each `impl` is a separate parameter, and it may only be the outermost part of a parameter type. Struct and enum parameters take no bounds.
- Generic bodies are checked twice: first **abstractly** (type parameters are treated as unknown types; only the methods their bounds provide and the operations valid on every type can be used: `==`, `!=`, `print`, `to_str`, `hash`, interpolation), then for each concrete combination of types. A separate copy is produced for each combination (monomorphization), so there is no runtime cost.
- At the call site, the compiler checks that the concrete types satisfy the bounds.

## 8. inout and exclusivity

- An `inout p: T` parameter accesses the caller's variable for the duration of the call. The call must pass `&place`.
- Parameters that aren't `inout` are immutable.
- **Exclusivity rule:** the same root variable may not appear in more than one `inout` argument of a call (`f(&a, &a)`, `f(&a.x, &a.y)` and `a.method(&a.field)` are errors).
- The other (non-inout) arguments of the same call see the value from **before** the modification.

## 9. Memory model

- `str` and `[T]` live on the heap and are reference counted. Copying increments a count; mutating shared data copies it first (copy-on-write).
- Enums that contain themselves (through a cycle) also live on the heap as reference-counted nodes; since enum payloads cannot be mutated in place, nodes are shared without copying. Releasing long chains is not recursive.
- Every value is released when its last owner goes out of scope (end of block, `return`, `break`, `continue`). There is no garbage collector.
- References can't be stored, so dangling references and use-after-free can't happen.
- Closures store copies of the values they capture in a reference-counted environment; they never hold references.
- Since reference cycles can't be created, reference counting never leaks.

## 10. Runtime errors (panics)

A panic writes `panik: <message>` to stderr and exits with code **101**. Causes:

- int overflow (`+ - * /`, unary `-`, `abs`; use the `wrapping_*` and `checked_*` methods for non-panicking arithmetic), division or modulo by zero
- array index out of bounds, invalid `slice`/`substr` range, `pop` on an empty array
- `unwrap`/`expect` on `None` or `Err`
- a failing `assert`, or a call to `panic(message)`
- `to_int` on a float that doesn't fit in an int (or a `u64` above the `i64` range); conversions like `u8(x)` when the value doesn't fit the target range
- `split` with an empty separator (`s.split("")`; use `chars()` for characters)
- a shift amount outside 0–63 (`<<`, `>>`)
- `byte(i)` out of bounds, `chr` with an invalid code point, `from_byte` outside 0–255
- `join`/`detach` called twice for the same task
- `send` on a closed channel, or closing a channel twice
- deadlock in the interpreter: `recv` waits on an empty channel that no remaining task can write to
- out of memory

## 11. Standard library

### Built-in functions

| Signature | Description |
|---|---|
| `print(x: any)` | prints the value followed by a newline |
| `write(x: any)` | prints without a newline |
| `to_str(x: any) -> str` | converts a value to a string |
| `to_int(x) -> int` | accepts every integer type and float; truncates floats |
| `to_float(x) -> float` | accepts every integer type and float |
| `i8(x)`, `i16(x)`, `i32(x)`, `u8(x)`, `u16(x)`, `u32(x)`, `u64(x)` | conversion from any integer type; panics if it doesn't fit |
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
| `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`, `exp`, `ln`, `log10`, `log2`, `cbrt`, `trunc` `(x: float) -> float` | angles in radians; `ln` is the natural logarithm; out-of-domain values give `NaN`/`inf` |
| `atan2(y: float, x: float)`, `hypot(x: float, y: float)` `-> float` | |
| `PI`, `TAU` | prelude constants (`float`); a user constant with the same name overrides them |
| `pow(base: float, exp: float) -> float` | |
| `rand(a: int, b: int) -> int` | random integer between a and b (inclusive) |
| `clock_ms() -> int` | Unix time in milliseconds |
| `min<T: Ord>(a: T, b: T) -> T`, `max<T: Ord>(a: T, b: T) -> T` | prelude |
| `hash(x: any) -> int` | structural hash; equal values have equal hashes |
| `repr(x: any) -> str` | debug representation (strings are quoted) |
| `chr(cp: int) -> str` | the character with Unicode code point `cp` (UTF-8) |
| `spawn<T>(f: fn() -> T) -> Task<T>` | runs `f` on a new thread (section 11, Task) |
| `cpu_count() -> int` | number of processors |
| `par_map<T, U>(xs: [T], f: fn(T) -> U) -> [U]` | prelude; `map` split over `cpu_count()` tasks, order kept |
| `from_byte(b: int) -> str` | a one-byte string (0–255; may build non-UTF-8 bytes that are joined later) |

### Integer methods

For `int` and every fixed-width integer type (`T` is the receiver's type):

| Method | Result |
|---|---|
| `wrapping_add(x: T)`, `wrapping_sub(x: T)`, `wrapping_mul(x: T)` | `T`: the result wraps to the type's bit width (two's complement); never panics |
| `checked_add(x: T)`, `checked_sub(x: T)`, `checked_mul(x: T)` | `Option<T>`: `None` on overflow |

### str methods

Methods use byte positions; `chars()` splits into UTF-8 characters. Case conversion uses Unicode's simple (one-to-one) mappings, independent of language; invalid UTF-8 bytes are left unchanged.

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
| `byte(i)` | `int`: the byte at position i (0–255) |
| `is_empty()` | `bool` |
| `trim_start()`, `trim_end()` | `str`: whitespace removed from one end |
| `lines()` | `[str]`: lines split on `\n` or `\r\n` (a trailing newline adds no empty line) |
| `split_whitespace()` | `[str]`: words separated by any run of whitespace |
| `rfind(s)` | `Option<int>`: last occurrence |
| `strip_prefix(p)`, `strip_suffix(p)` | `Option<str>`: the rest, if the text starts/ends with `p` |
| `split_once(sep)` | `Option<(str, str)>`: the parts before and after the first `sep` |
| `count(s)` | `int`: non-overlapping occurrences |
| `char_count()` | `int`: UTF-8 characters (`len()` counts bytes) |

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
| `enumerate()` | `[(int, T)]` |
| `zip(a)` | `[(T, U)]` (length of the shorter) |
| `is_empty()` | `bool` |
| `first()`, `last()` | `Option<T>` |
| `extend(a)`* | appends the elements of `a` |
| `concat(a)` | `[T]`: a new array with `a` appended |
| `rev()` | `[T]`: a reversed copy |
| `chunks(n)`, `windows(n)` | `[[T]]`: pieces of `n` elements / sliding windows |
| `dedup()` | `[T]`: a copy with consecutive repeats collapsed |
| `unique()` | `[T]`: distinct elements, in order of first appearance |
| `take(n)`, `skip(n)` | `[T]`: the first `n` elements / all but the first `n` (bounds are clamped) |
| `flat_map(f: fn(T) -> [U])` | `[U]` |
| `flatten()` | `[T]` (only `[[T]]`) |
| `partition(f)` | `([T], [T])`: elements for which `f` returns `true` / `false` |
| `group_by(f: fn(T) -> K)` | `Map<K, [T]>` |
| `sort_by_key(f: fn(T) -> K)`* | stable sort by key (`K: Ord`) |
| `min_by_key(f)`, `max_by_key(f)` | `Option<T>`: the first element with the smallest / largest key (`K: Ord`) |
| `min()`, `max()` | `Option<T>` (`T: Ord`) |
| `sorted()` | `[T]`: a sorted copy (`T: Ord`) |
| `binary_search(x)` | `Option<int>`: binary search in a sorted array (`T: Ord`) |
| `sum()` | `T`: the total; `T::zero()` for an empty array (`T: Add + Zero`; every number type) |

The methods that take closures are written in alang in the prelude (`impl<T> [T]`).

### Traits: Ord, Show and operator traits

| Trait | Method | Implemented by |
|---|---|---|
| `Ord` | `fn cmp(self, other: Self) -> int` (negative: less, 0: equal, positive: greater) | `int`, `float`, `str` |
| `Show` | `fn show(self) -> str` | (can't be implemented for `int`, `float`, `bool` or `str`) |
| `Add`, `Sub`, `Mul`, `Div`, `Rem` | `fn add(self, other: Self) -> Self` (`sub`, `mul`, `div`, `rem`) | number types; `Add`: also `str` |
| `Neg` | `fn neg(self) -> Self` | `int`, `i8`, `i16`, `i32`, `float` |
| `Zero` | `fn zero() -> Self` (the identity of addition; together with `Add` it gives arrays `sum()`) | every number type |
| `Iterator<T>` | `fn next(inout self) -> Option<T>`; provided consumers: `collect() -> [T]`, `count() -> int`, `fold(init, f)`, `each(f)`, `any(f)`, `all(f)`, `find(f) -> Option<T>`, `position(f) -> Option<int>`, `nth(n)`, `last()`; lazy adapters: `map(f)`, `filter(f)`, `take(n)`, `skip(n)`, `take_while(f)`, `enumerate()` (`(int, T)`), `zip(it)` (`(T, U)`), `chain(it)`. Sources: `xs.iter()`, `range(a, b)`, `iterate(seed, f)` | – |

On user types `a + b`, `a - b`, `a * b`, `a / b`, `a % b` and `-a` are rewritten to these methods; compound assignments such as `a += b` are treated as `a = a + b`.

### Option&lt;T&gt;

`enum Option<T> { Some(T), None }`

`is_some()`, `is_none()`, `unwrap()`, `expect(message)`, `unwrap_or(default)`, `unwrap_or_else(f)`, `map(f)`, `and_then(f)`, `filter(f)`, `or(o)`, `or_else(f)`, `is_some_and(f)`, `ok_or(err) -> Result<T, E>`

### Result&lt;T, E&gt;

`enum Result<T, E> { Ok(T), Err(E) }`

`is_ok()`, `is_err()`, `unwrap()`, `unwrap_err()`, `expect(message)`, `unwrap_or(default)`, `unwrap_or_else(f)`, `ok() -> Option<T>`, `err() -> Option<E>`, `map(f)`, `map_err(f)`, `and_then(f)`, `or_else(f)`, `is_ok_and(f)`

### Map&lt;K, V&gt;

An open-addressing hash table. Keys can be of any type (hashed structurally with `hash()`). Insert, lookup and remove are O(1) on average. `keys()`/`values()` return insertion order; `remove` moves the last entry into the removed entry's place. `==` and `hash` are order-independent: two maps with the same entries inserted in a different order are equal and hash the same, so nesting such as `Set<Set<int>>` works correctly.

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
| `items()` | `[(K, V)]` (insertion order) |
| `Map::from(pairs: [(K, V)])` | map from pairs (last value wins for a repeated key) |
| `update(k, default, f)`* | sets the value to `f(old)`; if the key is missing, inserts `f(default)` |
| `retain(f: fn(K, V) -> bool)`* | keeps only entries for which `f` returns `true` |
| `extend(other)`* | adds the other map's entries |
| `map_values(f: fn(V) -> W)` | `Map<K, W>` |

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
| `is_empty()` | `bool` |
| `clear()`* | removes everything |
| `union(other)`, `intersection(other)`, `difference(other)` | `Set<T>`: union, intersection, difference |
| `is_subset(other)` | `bool` |

### Task&lt;T&gt;

Returned by `spawn`. The closure given to `spawn` is **deep-copied** first (no reference counts are shared between threads), so tasks share no values and data races are impossible.

| Method | Result |
|---|---|
| `join()` | `T`: waits for the task and returns its result |
| `detach()` | lets the task run on without waiting; its result is discarded |

`join` or `detach` may be called once per task (also through copies of the `Task` value); a second call panics. A panic in any task ends the program. Unfinished tasks stop when `main` returns. A task that returns no value has type `Task<void>`. In the interpreter, tasks run on a single thread when their results are needed (`join`, `detach`, or a read from an empty channel).

### Chan&lt;T&gt;

An unbounded FIFO queue that carries values between tasks, created with `Chan::new()`. A channel is a handle (its copies refer to the same channel); values sent through it are deep-copied.

| Method | Result |
|---|---|
| `send(v: T)` | appends the value to the queue; panics if the channel is closed |
| `recv()` | `Option<T>`: waits until a value arrives; `None` once the channel is closed and empty |
| `try_recv()` | `Option<T>`: doesn't wait; `None` if no value is ready |
| `close()` | closes the channel (waiting `recv` calls wake up); a second call panics |

### Shared&lt;T&gt;

A shared, changeable cell created with `Shared::new(v)`. It is a handle: its copies (including the ones closures and tasks capture) refer to the same value. Values are deep-copied in and out, and every operation takes a lock.

| Method | Result |
|---|---|
| `get()` | `T`: a copy of the value |
| `set(v: T)` | replaces the value |
| `update(f: fn(T) -> T)` | `T`: replaces the value with `f(value)` in one step and returns the new value; `f` must not touch the same cell (it would deadlock) |

### Standard modules

Loaded with `import "std/name";`. Functions that can fail return `Result<_, str>`; the error text is in Turkish. In the interpreter they are implemented natively; in the playground only `std/json` works.

| Module | API |
|---|---|
| `std/net` | `TcpStream::connect(host, port)`, `connect_timeout(host, port, ms)`; methods `write(data) -> Result<int, str>`, `read(max)`*, `read_line()`* `-> Option<str>`, `read_exact(n)`*, `read_all()`*, `set_timeout(ms)`, `peer() -> str`, `local_port() -> int`, `close()`. `TcpListener::bind(host, port)`, `accept() -> Result<TcpStream, str>`, `port()`, `close()`. `UdpSocket::bind(host, port)`, `send_to(host, port, data)`, `recv_from(max) -> Result<UdpPacket, str>` (`UdpPacket { data, from }`), `set_timeout(ms)`, `port()`, `close()`. `resolve(host) -> Result<[str], str>` |
| `std/http` | `http_get(url)` (follows up to 5 redirects), `http_post(url, content_type, body)`, `http_request(method, url, headers: Map<str, str>, body)`, all `-> Result<HttpResponse, str>`. `HttpResponse { status, reason, headers, body }` with `HttpResponse::new/text/html/json(status, body)`, `with_header(name, value)`, `header(name) -> Option<str>`, `ok() -> bool`. `HttpServer::bind(host, port)`, `port()`, `handle_one(handler)`, `serve(handler)`, `serve_parallel(handler)` (each connection in its own task), `close()`, where `handler: fn(HttpRequest) -> HttpResponse`. `HttpRequest { method, path, query, headers, body, peer }` with `header(name)`, `param(name)`, `form(name)`. Lower level: `read_request(&conn)`, `write_response(conn, resp)`. URLs: `parse_url(url) -> Result<Url, str>` (`Url { scheme, host, port, path }`), `url_encode(s)`, `url_decode(s)`, `http_reason(code)`. `https://` uses the system `curl` |
| `std/json` | `json_parse(text) -> Result<Json, str>`; `enum Json { Null, Bool(bool), Num(float), Str(str), Arr([Json]), Obj([JsonField]) }`, `JsonField { key, value }`; `json_object()`, `json_array()`, `json_quote(s)`; methods `get(key)`, `at(i)` `-> Option<Json>`, `len()`, `keys()`, `items()`, `is_null()`, `as_str()`, `as_float()`, `as_int()`, `as_bool()` (Options), `with(key, value)`, `push(value)` (return a new value), `to_json()`, `pretty()`. Printing a `Json` prints compact JSON |
| `std/process` | `run_process(program, args: [str])`, `run_process_input(program, args, input)` `-> Result<ProcessOutput, str>` (`ProcessOutput { code, stdout, stderr }`, `success() -> bool`); `env_var(name) -> Option<str>`; `sleep_ms(ms)` |
| `std/fs` | `path_exists(path)`, `is_dir(path)` `-> bool`; `create_dir(path)` (with parents), `remove_path(path)` (a file or an empty directory), `append_file(path, content)` `-> Result<int, str>`; `list_dir(path) -> Result<[str], str>` (sorted names); `join_path(a, b) -> str` |

Methods marked `*` need a `var` receiver (they keep a read buffer).

## 12. Command line

```text
alang run [file.al] [args...]    compile and run
alang build [file.al] [-o out]   produce an executable (on Windows, .exe is added to an output without extension)
alang check [file.al]            check only
alang emit-c <file.al>           print the generated C code
alang interp [file.al] [args...] run with the interpreter, no C compiler (same output as `run`)
alang test [file.al]             run the test_* functions, each in its own process
alang fmt [files...] [--check]   format source code (in a project without files: every .al file); --check only reports
alang doc [file.al | std/mod] [-o out.md|.html] [--all]   API docs from comments (pub items only; --all for everything)
alang new <name>                 create a project directory
alang init                       turn the current directory into a project
alang add <name> --git <url> [--tag t | --branch b | --rev r] [--dir d]
alang add <name> --path <dir>    add a dependency
alang remove <name>              remove a dependency
alang fetch                      download the versions in alang.lock
alang update [name...]           update dependencies
alang lsp                        language server (LSP over stdin/stdout): diagnostics, hover, go to definition, symbols, completion
alang version
```

Inside a project (a directory with `alang.toml`, or below one) the file argument can be left out; the project's `main` file is used.

Environment variables: `CC` (the C compiler, e.g. `clang` or `zig cc`; if unset, `cc`, `gcc` and `clang` are tried in order), `ALANG_CFLAGS` (extra C compiler flags), `ALANG_CACHE` (the cache directory for packages and compiled C objects) and `ALANG_LANG` (message language: `tr` by default, `en` for English; the `--lang en|tr` flag works with every command too).

Compiler exit codes: `0` success, `1` compile error, `2` usage error. `run` returns the program's own exit code.

## 13. Packages

A project's `alang.toml`:

```toml
[package]
name = "app"          # letters, digits, _ and -
version = "0.1.0"
main = "main.al"      # optional, default main.al

[dependencies]
sqlite = { git = "https://github.com/ahmetozcan9211/alang", tag = "v1.0.0", dir = "packages/sqlite" }
helpers = { path = "../helpers" }
```

- A git dependency takes `git` and at most one of `tag`, `branch` and `rev` (none means the default branch); `dir` is the package's directory inside the repository. A path dependency is relative to `alang.toml`.
- `alang.lock` records the exact commit of every git dependency; `alang fetch` reproduces it and `alang update` moves it forward. `run`, `build`, `check`, `test` and `interp` download missing packages first.
- A package is a directory with a `lib.al`; its own `alang.toml` dependencies are resolved too. The dependency graph is flat: one name means one package, and two different sources for the same name are an error.
- Packages are cached in `ALANG_CACHE`, or `~/Library/Caches/alang` (macOS), `$XDG_CACHE_HOME/alang` / `~/.cache/alang` (Linux), `%LOCALAPPDATA%\alang` (Windows).

## 14. C interface (FFI)

```text
extern include "glue.c";            // pasted into the generated C after the runtime
extern object "big.c" "-DFLAG=1";   // compiled separately, cached; flags optional
extern lib "z";                     // -lz; prefixes windows:, unix:, linux:, macos:
extern fn name(a: int, s: str) -> Result<int, str>;
```

Paths are relative to the file that contains them; `"std/handles.c"` is the standard handle table (`al_h_new`, `al_h`, ...). Allowed types and their C ABI:

| alang | C |
|---|---|
| `int`, `float`, `bool` | `int64_t`, `double`, `bool` |
| `i8` ... `u64` | `int8_t` ... `uint64_t` |
| `str` parameter | `AlStr *`, borrowed (`data` is NUL-terminated, `len` bytes) |
| `[str]` parameter | `T_As *`, borrowed, may be `NULL` when empty |
| `str` return | `AlStr *`, owned by the caller (create with `al_str_new`, `al_str_c` or `al_buf_finish`) |
| no return type | `void` |
| `Result<T, str>` with `T` = `int`, `float`, `bool`, `str` | `bool name(..., T *out, AlStr **err)` |

`inout` parameters and other types are rejected. The interpreter and playground cannot call user C functions.

## 15. Known limitations (1.0)

- Closures capture values by copy; captured values can't be changed inside the closure (use `Shared<T>` for shared, changeable state).
- In `dyn` types, generic trait arguments must be concrete (`dyn Convert<T>` can't be written; use a trait bound instead).
- A trait (or one instance of a generic trait) can be implemented only once per type head (`impl Show for Box<int>` and `impl Show for Box<str>` can't both exist).
- A generic function can be used as a value only when its type parameters can be inferred from the expected type (calls like `xs.map(id)` need an annotation, because the result type is unknown).
- There is one floating-point type (`float`, 64-bit).
- Strings are indexed by byte (`chars()` gives characters); case conversion is not language-specific (Turkish `i`/`İ` follow the Unicode default).
- Tasks share no mutable variables; they communicate through channels, locked `Shared<T>` cells, `spawn` captures and `join` results. In the interpreter (and the playground) tasks run one after another on a single thread.
- Modules imported without `as` share one namespace; two such modules can't define the same name.
- Compiler messages are in Turkish.
