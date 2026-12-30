# The alang Guide

This guide teaches alang from scratch. Each chapter builds on the previous one, and we recommend trying the exercises at the end of the chapters. Every example in this guide is checked by the compiler's test suite, so you can copy it and run it as-is.

For complete details, see the [Language Reference](reference.md).

> Compiler error messages are in Turkish. Each one points at the exact line and column, and the [reference](reference.md) explains every rule they enforce.

## Contents

1. [Installation and your first program](#1-installation-and-your-first-program)
2. [Variables and types](#2-variables-and-types)
3. [Operators](#3-operators)
4. [Strings](#4-strings)
5. [Control flow](#5-control-flow)
6. [Functions](#6-functions)
7. [Arrays](#7-arrays)
8. [Structs and methods](#8-structs-and-methods)
9. [Enums and match](#9-enums-and-match)
10. [Error handling: Option, Result and ?](#10-error-handling-option-result-and-)
11. [Generics](#11-generics)
12. [Traits](#12-traits)
13. [Closures](#13-closures)
14. [Map and Set](#14-map-and-set)
15. [Modules](#15-modules)
16. [Input and output](#16-input-and-output)
17. [The memory model: how alang stays safe](#17-the-memory-model-how-alang-stays-safe)
18. [Using the compiler](#18-using-the-compiler)
19. [Where to go next](#19-where-to-go-next)

---

## 1. Installation and your first program

> To try alang without installing anything, open the [playground](https://ahmetozcan9211.github.io/alang/en/playground.html): alang runs right in your browser. The **▶ Run** link next to the runnable examples in this guide also opens the example in the playground.

The alang compiler is written in Rust and translates your programs to C. You need:

- [Rust](https://rustup.rs) (to build the compiler)
- A C compiler (GCC- or Clang-compatible): on macOS run `xcode-select --install`; on Linux, `gcc` or `clang`; on Windows, one of the options below

The C compiler is only needed for `alang run` and `alang build`; `alang check` and `alang interp` work without one.

```sh
cd alang
cargo build --release
# optionally put it on your PATH:
cp target/release/alang /usr/local/bin/
```

**On Windows:** MSVC (`cl.exe`) is not supported; you need a GCC- or Clang-compatible compiler. Options:

- Install [LLVM](https://github.com/llvm/llvm-project/releases) (`winget install LLVM.LLVM`); it puts `clang` on your PATH.
- Install MinGW-w64 GCC with [MSYS2](https://www.msys2.org) (`pacman -S mingw-w64-ucrt-x86_64-gcc`) and add `...\msys64\ucrt64\bin` to your PATH.
- Unpack the single-archive [Zig](https://ziglang.org/download/) toolchain and point alang at it: `set CC=zig cc` (in PowerShell, `$env:CC = "zig cc"`).

If `CC` is not set, alang tries `cc`, `gcc` and `clang` in that order. The compiler binary is `target\release\alang.exe`; copy it to a folder on your PATH.

Create a file called `hello.al`:

```alang
fn main() {
    print("Hello, world!");
}
```

Run it:

```sh
alang run hello.al
```

That's it. Every alang program starts at `main`. `print` writes a value followed by a newline.

To produce an executable, use `build`:

```sh
alang build hello.al      # creates ./hello (hello.exe on Windows)
./hello
```

> **VS Code users:** copy or symlink the `editors/vscode` folder to `~/.vscode/extensions/alang.alang` (`ln -s "$PWD/editors/vscode" ~/.vscode/extensions/alang.alang`) and restart VS Code. Besides syntax highlighting, you get errors as you type, type information on hover and go to definition ([chapter 18](#18-using-the-compiler)).

---

## 2. Variables and types

### let and var

```alang
fn main() {
    let name = "Ada";    // immutable
    var age = 36;        // mutable
    age = age + 1;
    print(name);
    print(age);
}
```

- A variable declared with `let` **cannot be changed**. The compiler stops you if you try.
- A variable declared with `var` can be reassigned and modified.

Use `let` by default, and reach for `var` only when a value really changes. This habit keeps code readable and safe.

### Basic types

| Type | Description | Examples |
|---|---|---|
| `int` | 64-bit signed integer | `42`, `-7`, `1_000_000` |
| `float` | 64-bit floating point | `3.14`, `2.5e-3` |
| `bool` | true/false | `true`, `false` |
| `str` | UTF-8 text | `"hello"` |

alang infers types, but you can write them explicitly:

```alang
fn main() {
    let a: int = 10;
    let b: float = 2.5;
    let c: bool = true;
    let d: str = "alang";
    print("{a} {b} {c} {d}");
}
```

### Constants

Use `const` for program-wide values. Constants are declared outside functions and always carry a type:

```alang
const PI: float = 3.14159;
const MAX_TRIES: int = 3;

fn main() {
    print(PI * 2.0);
    print(MAX_TRIES);
}
```

### No shadowing

Unlike some languages, alang does not let you declare the same name twice:

```alang
fn main() {
    let x = 1;
    // let x = 2;   // ERROR: 'x' is already defined (no shadowing)
    print(x);
}
```

This rule guarantees that a name always refers to one thing.

### Comments

```alang
// a line comment
/* a block
   comment */
fn main() {}
```

**Exercise 2.1:** Store your name, age and height (in metres, as a `float`) in variables and print them on a single line.

---

## 3. Operators

```alang
fn main() {
    print(7 + 3);     // 10
    print(7 - 3);     // 4
    print(7 * 3);     // 21
    print(7 / 3);     // 2   (integer division)
    print(7 % 3);     // 1   (remainder)
    print(7.0 / 2.0); // 3.5

    print(3 < 5 && 5 < 10);    // true
    print(!(1 == 1) || false); // false

    var n = 10;
    n += 5;    // n = n + 5
    n -= 3;
    n *= 2;
    n /= 4;
    n %= 4;
    print(n);
}
```

### int and float don't mix

alang never silently converts between int and float. You convert explicitly:

```alang
fn main() {
    let count = 3;
    let price = 2.5;
    // let total = count * price;           // ERROR
    let total = to_float(count) * price;   // 7.5
    print(total);
    print(to_int(7.9));                    // 7 (truncates)
}
```

### Overflow safety

Integer overflow, division by zero and out-of-bounds indexing are **never undefined behaviour** in alang. The program stops with a clear message (a "panic"):

```text
panik: toplama taşması        (panic: addition overflow)
```

A panicking program exits with status code 101.

Operator precedence (high to low): `!` and unary `-`, then `* / %`, `+ -`, `< <= > >=`, `== !=`, `&&`, `||`.

---

## 4. Strings

```alang
fn main() {
    let name = "World";
    let greeting = "Hello, " + name + "!";   // concatenation
    print(greeting);

    // interpolation: any expression inside braces
    let x = 6;
    print("{x} times 7 = {x * 7}");
    print("write literal braces by doubling them: {{ }}");
}
```

The interpolated expression can be of any type; arrays, structs and enums are printed in a readable form. One restriction: you can't use quotation marks inside the braces. Put the value into a variable first if you need to.

### String methods

```alang
fn main() {
    let s = "  Hello alang  ";
    print(s.trim());                  // "Hello alang"
    print(s.trim().upper());          // "HELLO ALANG"
    print(s.trim().lower());
    print(s.len());                   // length in bytes
    print(s.contains("alang"));       // true
    print("a,b,c".split(","));        // ["a", "b", "c"]
    print("cat".replace("c", "b"));   // "bat"
    print("ab".repeat(3));            // "ababab"
    print("hello".substr(0, 3));      // "hel"
    print("hello".starts_with("he"));
    print("hello".ends_with("lo"));
    print("hello".find("ll"));        // Some(2)
    print("naïve".chars());           // ["n", "a", "ï", "v", "e"]
}
```

Things to know about strings:

- `len()` and `substr()` work with **byte** positions. Non-ASCII characters take more than one byte in UTF-8. Use `chars()` to work character by character.
- `upper()` and `lower()` only convert ASCII letters.
- Strings are immutable. Methods return new strings.

Strings can be compared with `==`, `!=`, `<` and `>`; `<` and `>` compare in lexicographic order.

---

## 5. Control flow

### if / else

```alang
fn main() {
    let score = 75;
    if score >= 90 {
        print("A");
    } else if score >= 70 {
        print("B");
    } else {
        print("keep practising");
    }
}
```

No parentheses are needed around the condition, but braces are required. The condition must be a `bool`; `if 1 { }` is invalid.

### while

```alang
fn main() {
    var i = 0;
    while i < 3 {
        print(i);
        i += 1;
    }
}
```

### for: over ranges and arrays

```alang
fn main() {
    for i in 0..5 {          // 0, 1, 2, 3, 4  (5 excluded)
        write("{i} ");
    }
    print("");

    let fruits = ["apple", "pear", "cherry"];
    for f in fruits {
        print(f);
    }

    for _ in 0..2 {          // use _ when you don't need the variable
        print("again");
    }
}
```

`write` is like `print` but doesn't add a newline.

### break and continue

```alang
fn main() {
    for i in 0..10 {
        if i % 2 == 0 {
            continue;   // skip even numbers
        }
        if i > 7 {
            break;      // leave the loop
        }
        print(i);
    }
}
```

An infinite loop is written `while true { ... }` and exited with `break` or `return`.

**Exercise 5.1:** Print the numbers from 1 to 30, but print "Fizz" for multiples of 3, "Buzz" for multiples of 5 and "FizzBuzz" for multiples of both.

---

## 6. Functions

```alang
fn add(a: int, b: int) -> int {
    return a + b;
}

fn greet(name: str) {
    print("Hello {name}");
}

fn main() {
    print(add(2, 3));
    greet("Alan");
}
```

- Parameter types are always written.
- The return type follows `->`. Functions that return nothing omit it.
- A function that returns a value must `return` on every path; the compiler checks this.
- Functions can be called regardless of the order in which they're defined.

### Recursion

```alang
fn factorial(n: int) -> int {
    if n <= 1 {
        return 1;
    }
    return n * factorial(n - 1);
}

fn main() {
    print(factorial(10));
}
```

### Parameters are copies; inout modifies in place

A value passed to a function is the function's **own copy** and cannot be modified inside it. To modify the caller's variable, mark the parameter `inout` and put `&` in front of the argument:

```alang
fn increment(inout n: int) {
    n += 1;
}

fn swap(inout a: str, inout b: str) {
    let t = a;
    a = b;
    b = t;
}

fn main() {
    var counter = 0;
    increment(&counter);
    increment(&counter);
    print(counter);      // 2

    var x = "left";
    var y = "right";
    swap(&x, &y);
    print("{x} {y}");    // right left
}
```

The `&` at the call site is mandatory, so anyone reading the call can see which variables may change.

**The exclusivity rule:** the same variable cannot be passed as `inout` twice in one call. `swap(&x, &x)` is a compile error. This rule makes it impossible for two different names to refer to the same memory (aliasing). See [chapter 17](#17-the-memory-model-how-alang-stays-safe) for details.

---

## 7. Arrays

`[T]` is a growable array of elements of type `T`.

```alang
fn main() {
    var nums = [5, 3, 8];
    nums.push(1);                 // append
    print(nums);                  // [5, 3, 8, 1]
    print(nums[0]);               // 5
    nums[1] = 30;                 // replace an element
    print(nums.len());            // 4

    let last = nums.pop();        // remove the last: 1
    nums.insert(0, 99);           // insert at the front
    let first = nums.remove(0);   // remove index 0: 99
    print("{last} {first} {nums}");

    nums.sort();
    print(nums);                  // [5, 8, 30]
    print(nums.contains(8));      // true
    print(nums.index_of(30));     // Some(2)
    print(nums.slice(0, 2));      // [5, 8]
    nums.reverse();
    print(nums + [1, 2]);         // concatenation

    let empty: [str] = [];        // empty arrays need a type
    print(empty.len());

    let words = ["a", "b", "c"];
    print(words.join("-"));       // "a-b-c"
}
```

`sort()` works on arrays of `int`, `float` and `str`, and on arrays of any type that implements the `Ord` trait ([chapter 12](#12-traits)). Methods that take closures, such as `map`, `filter` and `fold`, are in [chapter 13](#13-closures).

An out-of-bounds index stops the program with a panic instead of corrupting memory:

```text
panik: indeks sınır dışı: indeks 3, uzunluk 3     (index out of bounds: index 3, length 3)
```

### Arrays are values

This is one of alang's most important properties: **assigning an array to another variable copies it.**

```alang
fn main() {
    var a = [1, 2, 3];
    let b = a;        // b is a copy of a
    a.push(4);
    print(a);         // [1, 2, 3, 4]
    print(b);         // [1, 2, 3]   (unchanged)
}
```

This copy is cheap: alang only actually copies the data when someone modifies it (copy-on-write). Don't hesitate to pass large arrays to functions.

### Nested arrays

```alang
fn main() {
    var grid: [[int]] = [];
    for i in 0..3 {
        var row: [int] = [];
        for j in 0..3 {
            row.push(i * 3 + j);
        }
        grid.push(row);
    }
    grid[1][1] = 0;
    print(grid);
}
```

**Exercise 7.1:** Write a function `spread` that takes an `[int]` and returns the difference between its largest and smallest element.

---

## 8. Structs and methods

A struct groups related values into one type:

```alang
struct Student {
    name: str,
    grades: [int],
}

fn average(s: Student) -> float {
    var total = 0;
    for g in s.grades {
        total += g;
    }
    return to_float(total) / to_float(s.grades.len());
}

fn main() {
    var s = Student { name: "Grace", grades: [90, 85] };
    s.grades.push(100);
    print(s);                 // Student { name: "Grace", grades: [90, 85, 100] }
    print(s.name);
    print(average(s));
}
```

Structs are values too: `let copy = s;` makes an independent copy. Two structs of the same type can be compared with `==`.

### Methods with impl

```alang
struct Rect {
    w: float,
    h: float,
}

impl Rect {
    // static function (no self): Rect::square(3.0)
    fn square(side: float) -> Rect {
        return Rect { w: side, h: side };
    }

    // self: reads the value
    fn area(self) -> float {
        return self.w * self.h;
    }

    // inout self: modifies the value in place
    fn scale(inout self, k: float) {
        self.w *= k;
        self.h *= k;
    }
}

fn main() {
    var r = Rect::square(2.0);
    print(r.area());     // 4.0
    r.scale(3.0);        // r must be 'var'
    print(r);            // Rect { w: 6.0, h: 6.0 }
}
```

- A `self` parameter reads the value (a copy).
- An `inout self` parameter modifies the value in place. Such methods can only be called on variables declared with `var`. You don't write `&` here; the method call takes care of it.
- Functions without `self` are called as `Type::function(...)`.

---

## 9. Enums and match

An enum lists the alternatives a value can take. Alternatives (variants) can carry data:

```alang
enum Shape {
    Circle(float),
    Rectangle(float, float),
    Point,
}

fn area(s: Shape) -> float {
    match s {
        Circle(r) => return 3.14159 * r * r,
        Rectangle(w, h) => return w * h,
        Point => return 0.0,
    }
}

fn main() {
    let shapes = [Shape::Circle(1.0), Rectangle(2.0, 3.0), Point];
    for s in shapes {
        print("{s}: {area(s)}");
    }
}
```

- Variants are written `Shape::Circle(1.0)`, or simply `Circle(1.0)` when no other enum has a variant with that name.
- `match` compares a value against patterns. The first matching arm runs.
- An arm body can be a single statement (`=> return x,`) or a braced block (`=> { ... }`).

### Exhaustiveness

The compiler checks that a `match` covers **every case**:

```text
hata: match tüm durumları kapsamıyor (eksik: Point); ...
      (match does not cover every case (missing: Point))
```

So when you add a new variant to an enum, the compiler points out every place that needs updating.

### Kinds of patterns

```alang
enum Command {
    Move(int, int),
    Say(str),
    Stop,
}

fn run(c: Command) {
    match c {
        Move(0, 0) => print("stay put"),        // nested literal pattern
        Move(x, _) => print("move to x = {x}"), // _ : don't care
        Say("hello") => print("hi!"),
        Say(text) => print(text),
        Stop => print("stop"),
    }
}

fn day(n: int) -> str {
    match n {
        1 => return "Monday",
        6 | 7 => return "Weekend",               // several patterns
        _ => return "Weekday",                   // everything else
    }
}

fn main() {
    run(Move(0, 0));
    run(Move(5, 2));
    run(Say("hello"));
    run(Say("how are you"));
    run(Stop);
    print(day(7));
}
```

Pattern kinds:

| Pattern | Meaning |
|---|---|
| `_` | matches anything |
| `x` | matches anything and binds it to `x` |
| `42`, `-1`, `"text"`, `true` | matches that literal value |
| `Variant`, `Variant(p1, p2)` | matches the variant; sub-patterns can nest |
| `Enum::Variant(...)` | a fully qualified variant |
| `p1 \| p2` | matches either (cannot bind variables) |

A `match` on `int` or `str` needs a `_` arm. Arms with nested literals (such as `Some(0)`) don't count as covering that variant completely.

---

## 10. Error handling: Option, Result and ?

alang has no `null` and no exceptions. Two standard enums are used instead.

### Option: a value that may be absent

```text
enum Option<T> { Some(T), None }
```

```alang
fn first_even(xs: [int]) -> Option<int> {
    for x in xs {
        if x % 2 == 0 {
            return Some(x);
        }
    }
    return None;
}

fn main() {
    match first_even([1, 3, 4]) {
        Some(x) => print("found: {x}"),
        None => print("none"),
    }
    print(first_even([1, 3]).unwrap_or(-1));   // -1
    print(first_even([2]).unwrap());           // 2
    print(first_even([1]).is_none());          // true
}
```

### Result: success or failure

```text
enum Result<T, E> { Ok(T), Err(E) }
```

```alang
fn divide(a: int, b: int) -> Result<int, str> {
    if b == 0 {
        return Err("cannot divide by zero");
    }
    return Ok(a / b);
}

fn main() {
    match divide(10, 2) {
        Ok(v) => print("result {v}"),
        Err(e) => print("error: {e}"),
    }
    print(divide(1, 0));           // Err("cannot divide by zero")
}
```

### The ? operator

`?` propagates errors automatically. If the value is `Err` (or `None`), the function returns that error immediately. Otherwise it unwraps the value:

```alang
fn divide(a: int, b: int) -> Result<int, str> {
    if b == 0 {
        return Err("cannot divide by zero");
    }
    return Ok(a / b);
}

fn compute(a: int, b: int, c: int) -> Result<int, str> {
    let x = divide(a, b)?;      // returns here on error
    let y = divide(x, c)?;
    return Ok(x + y);
}

fn main() {
    print(compute(100, 5, 2));  // Ok(30)
    print(compute(1, 0, 2));    // Err("cannot divide by zero")
}
```

`?` can only be used in functions that return the same family: an Option inside a function returning Option, or a Result inside a function returning a Result with the same error type.

### Helper methods

| Option | Result |
|---|---|
| `is_some()`, `is_none()` | `is_ok()`, `is_err()` |
| `unwrap()`: panics if empty | `unwrap()`, `unwrap_err()` |
| `expect("message")` | `expect("message")` |
| `unwrap_or(default)` | `unwrap_or(default)` |
| | `ok()`: converts to `Option<T>` |

> `unwrap()` means "this cannot fail". If you're not sure, use `match`, `unwrap_or` or `?`.

---

## 11. Generics

Generics let you write code once and use it with many types.

### Generic functions

```alang
fn largest<T: Ord>(xs: [T]) -> Option<T> {
    if xs.len() == 0 {
        return None;
    }
    var m = xs[0];
    for x in xs {
        if x > m {
            m = x;
        }
    }
    return Some(m);
}

fn main() {
    print(largest([3, 9, 2]));            // Some(9)
    print(largest(["apple", "zucchini"])); // Some("zucchini")
    print(largest([1.5, 0.5]));           // Some(1.5)
}
```

The compiler infers `T` from the arguments. `T: Ord` is a **trait bound**: it says "whatever `T` is, it must be comparable with `>`". Without the bound, `>` can't be used in a generic body, because not every type can be ordered. Traits are covered in detail in [chapter 12](#12-traits).

Generic functions are checked twice: first while `T` is still unknown (only the operations its bounds allow can be used), then for each concrete type. The compiler produces a separate copy for each type, so there is no runtime cost.

### Generic structs and methods

```alang
struct Stack<T> {
    items: [T],
}

impl<T> Stack<T> {
    fn new() -> Stack<T> {
        return Stack { items: [] };
    }

    fn push(inout self, x: T) {
        self.items.push(x);
    }

    fn pop(inout self) -> Option<T> {
        if self.items.len() == 0 {
            return None;
        }
        return Some(self.items.pop());
    }
}

fn main() {
    var s: Stack<str> = Stack::new();   // T = str (from the annotation)
    s.push("a");
    s.push("b");
    print(s.pop());                     // Some("b")
}
```

### Type inference

The compiler infers type parameters from the arguments and from the expected type. When it can't, it asks for an annotation:

```alang
fn main() {
    let a: Option<int> = None;   // None alone isn't enough: annotate
    let b = Some(5);             // clearly an Option<int>
    print(a == None);
    print(b);
}
```

The prelude also includes the generic functions `min(a, b)` and `max(a, b)` (both need `T: Ord`).

---

## 12. Traits

A trait describes a **behavior** that several types share, such as "has an area", "can be turned into text" or "can be ordered". A trait contains only method signatures, and optionally default bodies. Types provide the methods with `impl Trait for Type`.

### Defining and implementing a trait

```alang
trait Shape {
    fn area(self) -> float;
    fn name(self) -> str;

    // default method: an implementing type may write its own version
    fn describe(self) -> str {
        return "{self.name()}, area {self.area()}";
    }
}

struct Circle {
    r: float,
}

struct Rect {
    w: float,
    h: float,
}

impl Shape for Circle {
    fn area(self) -> float {
        return 3.14159 * self.r * self.r;
    }
    fn name(self) -> str {
        return "circle";
    }
}

impl Shape for Rect {
    fn area(self) -> float {
        return self.w * self.h;
    }
    fn name(self) -> str {
        return "rectangle";
    }
    fn describe(self) -> str {
        return "{self.w} x {self.h} rectangle";
    }
}

fn main() {
    let c = Circle { r: 1.0 };
    let r = Rect { w: 2.0, h: 3.0 };
    print(c.describe());   // circle, area 3.14159
    print(r.describe());   // 2.0 x 3.0 rectangle
    print(r.area());       // 6.0
}
```

- Methods without a body (ending in `;`) are **required**. If an impl leaves one out, the compiler tells you which method is missing.
- Methods with a body are **defaults**: if the implementing type doesn't write one, the trait's version is used.
- The signature in the impl must match the trait exactly (parameters, `inout self` and return type).
- Trait methods are called like the type's own methods. A type can't have two methods with the same name.

### Trait bounds

In a generic function, `T: Trait` says "`T` can be any type that implements this trait". Inside the function, values of type `T` can only use the methods their bounds provide:

```alang
trait Shape {
    fn area(self) -> float;
}

struct Square {
    a: float,
}

impl Shape for Square {
    fn area(self) -> float {
        return self.a * self.a;
    }
}

fn total_area<T: Shape>(xs: [T]) -> float {
    var t = 0.0;
    for x in xs {
        t = t + x.area();
    }
    return t;
}

fn main() {
    print(total_area([Square { a: 1.0 }, Square { a: 2.0 }]));   // 5.0
}
```

Several bounds are joined with `+`: `fn f<T: Show + Ord>(x: T)`. If you call the function with a type that doesn't meet the bound, the error points at the call:

```text
hata: 'Point' tipi 'Shape' trait'ini uygulamıyor ('total_area' için T: Shape gerekli; 'impl Shape for Point' ekleyin)
      (type 'Point' does not implement trait 'Shape' ('total_area' needs T: Shape; add 'impl Shape for Point'))
```

Generic bodies are also checked before `T` is known. If you call `x.area()` without the bound, you get an error even if the function is never called:

```text
hata: 'T' tipinin 'area' adında bir metodu yok; trait sınırı ekleyin: T: Shape
      (type 'T' has no method named 'area'; add a trait bound: T: Shape)
```

`==` and `!=` work structurally on every type and need no bound. `print`, `to_str` and `"{x}"` also work on every type.

### Built-in traits: Ord and Show

The prelude defines two traits:

| Trait | Method | What it gives you |
|---|---|---|
| `Ord` | `fn cmp(self, other: Self) -> int` | `<`, `<=`, `>`, `>=`, `sort()`, `min`, `max` |
| `Show` | `fn show(self) -> str` | `print`, `to_str` and `"{x}"` use this text |

`int`, `float` and `str` already implement `Ord`. `cmp` must return a negative number if `self` is smaller, 0 if they are equal, and a positive number if `self` is larger:

```alang
struct Version {
    major: int,
    minor: int,
}

impl Ord for Version {
    fn cmp(self, o: Version) -> int {
        if self.major != o.major {
            return self.major - o.major;
        }
        return self.minor - o.minor;
    }
}

impl Show for Version {
    fn show(self) -> str {
        return "v{self.major}.{self.minor}";
    }
}

fn main() {
    var vs = [Version { major: 2, minor: 0 }, Version { major: 1, minor: 10 }, Version { major: 1, minor: 2 }];
    vs.sort();
    print(vs);                      // [v1.2, v1.10, v2.0]
    print(vs[0] < vs[1]);           // true
    print(max(vs[0], vs[2]));       // v2.0
    print("newest: {vs[2]}");       // newest: v2.0
    print(Some(vs[0]));             // Some(v1.2)
}
```

`Show` is used inside nested values too: when a `[Version]` or an `Option<Version>` is printed, each element is shown with its own `show` method. Types that don't implement `Show` use the default form (`Version { major: 1, minor: 2 }`).

### Self and static methods

Inside a trait, `Self` stands for the type that implements it. Methods that don't take `self` are **static**; in generic code they are called as `T::method()`. You can also implement traits for the built-in types (`int`, `float`, `bool`, `str`, `[T]`):

```alang
trait Monoid {
    fn empty() -> Self;
    fn combine(self, o: Self) -> Self;
}

impl Monoid for int {
    fn empty() -> int {
        return 0;
    }
    fn combine(self, o: int) -> int {
        return self + o;
    }
}

impl Monoid for str {
    fn empty() -> str {
        return "";
    }
    fn combine(self, o: str) -> str {
        return self + o;
    }
}

fn combine_all<T: Monoid>(xs: [T]) -> T {
    var result = T::empty();
    for x in xs {
        result = result.combine(x);
    }
    return result;
}

fn main() {
    print(combine_all([1, 2, 3]));         // 6
    print(combine_all(["a", "b", "c"]));   // abc
}
```

`Self` also works in ordinary `impl` blocks: `fn new(x: int) -> Self { return Self { x: x }; }`.

### Generic impls

You can implement a trait for a generic type and put bounds on its type parameters:

```alang
struct Box<T> {
    content: T,
}

impl<T: Show> Show for Box<T> {
    fn show(self) -> str {
        return "Box(" + self.content.show() + ")";
    }
}

struct Apple {
    grams: int,
}

impl Show for Apple {
    fn show(self) -> str {
        return "{self.grams} g apple";
    }
}

fn main() {
    print(Box { content: Apple { grams: 150 } });   // Box(150 g apple)
    print(Box { content: 5 });                      // Box { content: 5 }
}
```

`Box<T>` implements `Show` only when `T` implements `Show` too. `int` doesn't implement `Show`, so `Box<int>` uses the default form.

**Exercise 12.1:** Define an `Animal` trait with methods `sound(self) -> str` and `name(self) -> str`. Implement it for `Cat` and `Dog`. Write a generic `choir` function that prints `"<name> says <sound>"` for each animal in an array.

---

## 13. Closures

A closure is an anonymous function that can be passed around like a value. It is written with `fn`:

```alang
fn main() {
    let double = fn(x: int) -> int {
        return x * 2;
    };
    let square = fn(x: int) => x * x;   // short form: => expression
    print(double(5));                    // 10
    print(square(5));                    // 25
}
```

- In block form (`{ ... }`), the return type is written with `->`. If you leave it out, it is inferred from the first `return` statement.
- In the short form (`=> expression`), the return type is inferred from the expression.
- Parameter types can be left out when the expected type is known (see below).

### Function types

Functions have types too: `fn(int) -> int`, `fn(str, str) -> bool` for one taking two `str`s and returning `bool`, or `fn(int)` for one that returns nothing. Functions can be passed as arguments, returned, and stored in variables, arrays and struct fields. Named functions and methods (`Point::length`) can be used as values too:

```alang
fn twice(f: fn(int) -> int, x: int) -> int {
    return f(f(x));
}

fn add_one(x: int) -> int {
    return x + 1;
}

fn main() {
    print(twice(add_one, 5));                // 7
    print(twice(fn(x) => x * 10, 5));        // 500
    let ops = [add_one, fn(x: int) => x - 1];
    print(ops[1](10));                       // 9
}
```

We didn't write the type of `x` in `fn(x) => x * 10`: `twice` expects a `fn(int) -> int`, so the compiler knows it.

### Capture: values are copied

Closures can use variables from their surroundings. In alang, capture is **by copy**: the closure keeps a copy of the value as it was when the closure was created. Changing the variable later doesn't affect the closure, and the closure can't change the value it captured:

```alang
fn adder(n: int) -> fn(int) -> int {
    return fn(x) => x + n;      // n is copied
}

fn main() {
    let add_ten = adder(10);
    print(add_ten(5));          // 15

    var name = "Ada";
    let greet = fn() => "Hello " + name;
    name = "Alan";
    print(greet());             // Hello Ada
    print(name);                // Alan
}
```

This rule protects alang's memory model. Closures never hold references, so no matter how long a closure lives, it can't leave a dangling reference, and no lifetimes are needed. If you try to change a captured value:

```text
hata: 'counter' kapanış tarafından yakalandı; kapanışlar değerleri kopyalayarak yakalar ve bu kopyalar değiştirilemez
      ('counter' is captured by a closure; closures capture values by copy and those copies can't be changed)
```

If you need changing state, pass the value in as a parameter and return the new value (`fold` does this for you).

### Closures with arrays

The prelude adds methods to arrays that take closures:

```alang
fn main() {
    let xs = [1, 2, 3, 4, 5, 6];
    print(xs.map(fn(x) => x * x));                 // [1, 4, 9, 16, 25, 36]
    print(xs.filter(fn(x) => x % 2 == 0));         // [2, 4, 6]
    print(xs.fold(0, fn(acc, x) => acc + x));      // 21
    print(xs.any(fn(x) => x > 5));                 // true
    print(xs.all(fn(x) => x > 0));                 // true
    print(xs.count(fn(x) => x > 2));               // 4
    print(xs.find(fn(x) => x > 3));                // Some(4)
    print(xs.position(fn(x) => x == 3));           // Some(2)

    var words = ["olive", "fig", "cherry"];
    words.sort_by(fn(a, b) => a.len() - b.len());
    print(words);                                  // ["fig", "olive", "cherry"]

    ["a", "b"].each(fn(s) => print("> " + s));    // prints "> a" and "> b"
}
```

| Method | Description |
|---|---|
| `map(f)` | A new array with `f` applied to each element |
| `filter(f)` | Only the elements where `f(x)` is true |
| `fold(init, f)` | Accumulates left to right: `f(f(init, x0), x1)...` |
| `each(f)` | Calls `f` for each element |
| `any(f)` / `all(f)` | Does at least one / every element satisfy `f`? |
| `count(f)` | How many elements satisfy `f` |
| `find(f)` | The first element that satisfies `f` (`Option<T>`) |
| `position(f)` | The index of the first element that satisfies `f` (`Option<int>`) |
| `sort_by(cmp)` | Stable sort; `a` comes first when `cmp(a, b)` is negative (needs `var`) |

All of these methods are written in alang itself, in the prelude (`impl<T> [T] { ... }`). You can add your own methods to built-in types the same way: `impl int { fn squared(self) -> int { return self * self; } }`.

### Closures and generics

```alang
fn apply<T, U>(xs: [T], f: fn(T) -> U) -> [U] {
    var result: [U] = [];
    for x in xs {
        result.push(f(x));
    }
    return result;
}

struct Button {
    label: str,
    on_click: fn(str) -> str,
}

fn main() {
    print(apply(["a", "bb", "ccc"], fn(s) => s.len()));   // [1, 2, 3]

    let b = Button { label: "Save", on_click: fn(l) => l + " clicked" };
    print(b.on_click(b.label));                           // Save clicked
}
```

`T = str` is known from the argument, so the type of `s` doesn't need to be written. `U = int` is inferred from the closure's body. A struct field of function type can be called like a method: `b.on_click(...)`.

**Exercise 13.1:** Using `filter` and `map`, write a function `shout_long` that takes a `[str]` and returns the words longer than 3 letters, in upper case.

---

## 14. Map and Set

`Map<K, V>` is a hash table that maps keys to values. The key can be any type (`int`, `str`, a struct, an enum...). Hashes are computed automatically for every type.

```alang
fn main() {
    var grades: Map<str, int> = Map::new();
    grades.set("Ali", 85);
    grades.set("Ayse", 92);
    grades.set("Ali", 90);               // updates

    print(grades.get("Ali"));            // Some(90)
    print(grades.get("Mehmet"));         // None
    print(grades.get_or("Mehmet", 0));   // 0
    print(grades.has("Ayse"));           // true
    print(grades.len());                 // 2
    print(grades);                       // {"Ali": 90, "Ayse": 92}

    for name in grades.keys() {
        print("{name}: {grades.get_or(name, 0)}");
    }
    print(grades.remove("Ali"));         // Some(90)
}
```

- Insert, lookup and remove take constant time on average (O(1)).
- `keys()` and `values()` return entries in insertion order. `remove()` moves the last key into the removed key's place, so the order can change after a removal.
- Other methods: `is_empty()`, `clear()`, `values()`.

Structs can be keys too:

```alang
struct Pos {
    x: int,
    y: int,
}

fn main() {
    var map: Map<Pos, str> = Map::new();
    map.set(Pos { x: 0, y: 0 }, "start");
    map.set(Pos { x: 3, y: 4 }, "treasure");
    print(map.get(Pos { x: 3, y: 4 }));                       // Some("treasure")
    print(hash(Pos { x: 1, y: 2 }) == hash(Pos { x: 1, y: 2 }));  // true
}
```

### Set

`Set<T>` is a collection of unique elements:

```alang
fn main() {
    var s = Set::from([3, 1, 3, 2, 1]);
    print(s.len());        // 3
    print(s.has(2));       // true
    s.add(10);
    s.remove(1);
    print(s);              // {3, 10, 2}
    print(s.items());      // [3, 10, 2]
}
```

Methods: `Set::new()`, `Set::from(array)`, `len()`, `has(x)`, `add(x)`, `remove(x)` (returns `true` if the element was there) and `items()`.

---

## 15. Modules

You can split a program across several files. `import` makes everything in the named file (functions, types, constants) available:

```text
// geometry.al
const PI: float = 3.141592653589793;

struct Circle { r: float }

impl Circle {
    fn area(self) -> float { return PI * self.r * self.r; }
}
```

```text
// main.al
import "geometry.al";

fn main() {
    let c = Circle { r: 2.0 };
    print(c.area());
}
```

- The path is resolved relative to the folder of the file containing the `import`.
- A file imported more than once is loaded only once.
- All names share one namespace; two files can't define functions with the same name.

See `examples/moduller.al` for a complete example.

---

## 16. Input and output

```alang
fn main() {
    // command-line arguments: alang run program.al one two
    let arguments = args();
    print(arguments);

    // writing and reading files
    match write_file("note.txt", "line 1\nline 2") {
        Ok(n) => print("wrote {n} bytes"),
        Err(e) => print("could not write: {e}"),
    }
    match read_file("note.txt") {
        Ok(content) => print(content.split("\n")),
        Err(e) => print("could not read: {e}"),
    }
}
```

To read a line from the keyboard (standard input):

```alang
fn main() {
    write("Your name: ");
    match read_line() {
        Some(name) => print("Hello {name}!"),
        None => print("no input"),
    }
}
```

`read_line()` returns `None` at the end of input, so you can read all input with a loop:

```alang
fn main() {
    var total = 0;
    while true {
        match read_line() {
            Some(line) => total += parse_int(line.trim()).unwrap_or(0),
            None => break,
        }
    }
    print("total: {total}");
}
```

Other helpers: `parse_int(s)` and `parse_float(s)` return an `Option`. `to_str(x)` converts any value to a string. `rand(a, b)` returns a random integer between a and b (inclusive). `clock_ms()` returns the time in milliseconds. `exit(code)` ends the program.

---

## 17. The memory model: how alang stays safe

alang shares Rust's goal of memory safety without a garbage collector, but takes a different road to get there.

### The problem

Most memory bugs come from **aliasing**: two different names refer to the same memory, one of them changes or frees it, and the other doesn't know. That's how dangling pointers, use-after-free and data races happen.

Rust solves this by **tracking references**. The borrow checker and lifetimes prove at compile time how long each reference lives and who may modify it. The approach is powerful but hard to learn.

### alang's solution: value semantics

alang simply **doesn't let you store references**:

1. **Every value is independent.** Assignment and parameter passing logically copy the value. After `let b = a;`, `a` and `b` never affect each other.
2. **A reference exists only through `inout`, and only for the duration of a call.** An `inout` parameter disappears when the call returns; there is no way to store a reference in a variable, struct or array. Closures capture variables by copying them, not by reference. So dangling references can't exist, and there are no lifetimes to write.
3. **The exclusivity rule.** A variable cannot be passed as `inout` twice in the same call, so two names can never refer to the same value inside a function.

### Isn't copying slow?

No. Arrays and strings use **reference counting** and **copy-on-write**:

- `let b = a;` really just increments a counter. The data is shared.
- When someone wants to modify a shared array (`a.push(4)`) and the array has another owner, a copy is made first. If there's only one owner, the change happens in place.
- When the last owner of a value goes out of scope, the memory is freed **immediately**. There's no garbage collector and no pauses; memory use is deterministic.

From the outside everything behaves as if it were copied, but copies only happen when they're needed.

### Runtime safety

Anything that can't be caught at compile time produces a controlled **panic** instead of undefined behaviour:

- integer overflow and division by zero
- out-of-bounds array access and invalid ranges
- `pop()` on an empty array
- `unwrap()` on `None` or `Err`
- a failed `assert`

### Compared with Rust

| | Rust | alang |
|---|---|---|
| Memory safety | yes | yes |
| Garbage collector | no | no |
| Lifetime annotations | sometimes | never |
| Storing references | yes (checked by the borrow checker) | no (`inout` lasts only for a call) |
| Shared mutation | `&mut` rules | the exclusivity rule |
| Cost of copying | explicit `.clone()` | automatic and cheap (copy-on-write) |
| Learning curve | steep | gentle |

This model has a price too: cyclic data structures (doubly linked lists, tree nodes pointing to their parents) can't be built directly. They're built with indices instead; for example, nodes live in an array and refer to each other by index. This technique is already common in game engines and compilers.

---

## 18. Using the compiler

```sh
alang run file.al [args...]    # compile and run
alang build file.al -o prog    # produce an executable
alang check file.al            # only check for errors (fast)
alang emit-c file.al           # show the generated C code
alang interp file.al [args...] # run with the interpreter, no C compiler needed
alang lsp                      # language server (for editors)
alang version
```

### Reading error messages

```text
hata: 'x' değiştirilemez; değiştirmek için 'var' ile tanımlayın (parametreler için 'inout')
 --> program.al:3:5
  |
3 |     x = 2;
  |     ^
```

(Translation: "'x' cannot be modified; declare it with 'var' to modify it ('inout' for parameters)".)

Each error shows the file name, line and column, the source line, and a caret pointing at the exact spot. The compiler reports several errors at once (the first error in each function).

### Editor support

`alang lsp` is a language server that speaks the Language Server Protocol. The extension in `editors/vscode` starts it automatically and provides:

- **Errors as you type:** compiler errors get a red squiggle; no need to save.
- **Hover:** a variable's type, a function's signature, a struct's fields.
- **Go to definition** (F12 or Cmd/Ctrl+click): also into imported files and the prelude.
- **Document symbols** (Cmd/Ctrl+Shift+O) and **completion**.
- An **alang: Run file** command (Cmd/Ctrl+F5).

The extension looks for the compiler in the `alang.serverPath` setting first, then in the workspace's `target/release/alang`, and finally on `PATH`. In other editors that support LSP (Neovim, Helix, Zed...), just configure `alang lsp` as the server command.

### The interpreter and the playground

`alang interp` interprets the program directly instead of translating it to C, so it needs no C compiler. Its output, panic messages and exit code are identical to `alang run` (the tests check this for every example), but it is slower than a compiled program. It is handy for quick experiments and for machines without a C compiler.

The same interpreter, compiled to WebAssembly, powers the [playground](https://ahmetozcan9211.github.io/alang/en/playground.html): errors show up as you type, and the program runs in your browser without being sent to any server. In the playground `import` and command-line arguments are unavailable, file operations happen in memory only, and very deep recursion (beyond roughly 1000 levels) may hit the browser's stack limit. **Share** puts the code into a link, and **Show C code** displays the C code the compiler generates.

### Environment variables

- `CC`: the C compiler to use; may be several words, e.g. `zig cc` (if unset, `cc`, `gcc` and `clang` are tried in order)
- `ALANG_CFLAGS`: extra flags passed to the C compiler, for example when debugging:

```sh
ALANG_CFLAGS="-g -fsanitize=address" alang run program.al
```

---

## 19. Where to go next

- Study the programs in `examples/`. `hesap_makinesi.al` (a tokenizer and parser for arithmetic), `hayat_oyunu.al` (Game of Life), `kelime_sayaci.al` (a word counter), `traitler.al` (traits) and `kapanislar.al` (closures) combine many features.
- Read the [Language Reference](reference.md) for every detail.
- Write your own projects: a to-do list, a text adventure, a JSON parser...

### Exercise solutions

<details>
<summary>2.1</summary>

```alang
fn main() {
    let name = "Ada";
    let age = 36;
    let height = 1.65;
    print("{name}, {age} years old, {height} m");
}
```
</details>

<details>
<summary>5.1: FizzBuzz</summary>

```alang
fn main() {
    for i in 1..31 {
        if i % 15 == 0 {
            print("FizzBuzz");
        } else if i % 3 == 0 {
            print("Fizz");
        } else if i % 5 == 0 {
            print("Buzz");
        } else {
            print(i);
        }
    }
}
```
</details>

<details>
<summary>7.1</summary>

```alang
fn spread(xs: [int]) -> int {
    var hi = xs[0];
    var lo = xs[0];
    for x in xs {
        hi = max(hi, x);
        lo = min(lo, x);
    }
    return hi - lo;
}

fn main() {
    print(spread([4, 9, 1, 7]));   // 8
}
```
</details>

<details>
<summary>12.1</summary>

```alang
trait Animal {
    fn name(self) -> str;
    fn sound(self) -> str;
}

struct Cat { called: str }
struct Dog { called: str }

impl Animal for Cat {
    fn name(self) -> str { return self.called; }
    fn sound(self) -> str { return "meow"; }
}

impl Animal for Dog {
    fn name(self) -> str { return self.called; }
    fn sound(self) -> str { return "woof"; }
}

fn choir<T: Animal>(xs: [T]) {
    for a in xs {
        print("{a.name()} says {a.sound()}");
    }
}

fn main() {
    choir([Cat { called: "Tom" }, Cat { called: "Felix" }]);
    choir([Dog { called: "Rex" }]);
}
```

All elements of an array must have the same type, so cats and dogs go in separate arrays. To keep different types in one array, use an enum.
</details>

<details>
<summary>13.1</summary>

```alang
fn shout_long(xs: [str]) -> [str] {
    return xs.filter(fn(w) => w.len() > 3).map(fn(w) => w.upper());
}

fn main() {
    print(shout_long(["one", "desk", "and", "pencil"]));   // ["DESK", "PENCIL"]
}
```
</details>
