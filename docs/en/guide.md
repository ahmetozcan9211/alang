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
19. [The standard library: networking, HTTP, JSON, processes, files](#19-the-standard-library-networking-http-json-processes-files)
20. [Projects and packages](#20-projects-and-packages)
21. [Working with C (FFI)](#21-working-with-c-ffi)
22. [Tasks: concurrency](#22-tasks-concurrency)
23. [Tests](#23-tests)
24. [Where to go next](#24-where-to-go-next)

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

### Math functions

`abs`, `sqrt`, `pow`, `floor`, `ceil`, `round`, `trunc`, trigonometry (`sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`), hyperbolic functions, `exp`, `ln`, `log10`, `log2`, `cbrt` and `hypot` are built in, and the constants `PI` and `TAU` are ready to use:

```alang
fn main() {
    let r = 2.0;
    print("area: {PI * r * r:.2}");        // area: 12.57
    print("{sin(PI / 6.0):.3}");           // 0.500
    print("{hypot(3.0, 4.0)}");            // 5.0
    print("{ln(exp(1.0))}");               // 1.0
}
```

### Overflow safety

Integer overflow, division by zero and out-of-bounds indexing are **never undefined behaviour** in alang. The program stops with a clear message (a "panic"):

```text
panik: toplama taşması        (panic: addition overflow)
```

A panicking program exits with status code 101.

Where overflow is expected (hash functions, counters), use the integer methods: `wrapping_add`, `wrapping_sub` and `wrapping_mul` wrap the result to the type's bit width; `checked_add`, `checked_sub` and `checked_mul` return `None` on overflow:

```alang
fn main() {
    let m = 9223372036854775807;
    print(m.wrapping_add(1));       // -9223372036854775808
    print(m.checked_add(1));        // None
    print(20.checked_mul(5));       // Some(100)
    let b: u8 = 250;
    print(b.wrapping_add(10));      // 4
}
```

### Bitwise operations

Integers can also be manipulated bit by bit. Numbers can be written in hex (`0xff`), octal (`0o17`) and binary (`0b1010`) too:

```alang
const READ: int = 0b001;
const WRITE: int = 0b010;
const EXEC: int = 0b100;

fn main() {
    print(0b1100 & 0b1010);   // 8   (and)
    print(0b1100 | 0b0011);   // 15  (or)
    print(0b1100 ^ 0b1010);   // 6   (xor)
    print(1 << 10);           // 1024
    print(-16 >> 2);          // -4  (sign is kept)
    print(!0);                // -1  (! on an int flips its bits)
    print(0xff);              // 255

    var perm = READ | WRITE;
    print(perm & WRITE != 0); // true
    perm &= !WRITE;           // clear the WRITE bit
    perm |= EXEC;
    print(perm);              // 5
}
```

The shift amount must be between 0 and 63; otherwise the program panics. `&`, `|` and `^` also work on bools (without short-circuiting).

Operator precedence (high to low): `!` and unary `-`, then `* / %`, `+ -`, `<< >>`, `&`, `^`, `|`, `< <= > >=`, `== !=`, `&&`, `||`.

---

### Fixed-width integers

`int` is enough for most work. For byte data, file formats, network protocols and C libraries there are integers of specific widths too: `i8`, `i16`, `i32`, `u8`, `u16`, `u32` and `u64` (`i64` is another name for `int`):

```alang
fn main() {
    let a: u8 = 200;          // the literal takes its type from context
    let b: u8 = 55;
    print(a + b);             // 255
    print(a << 1);            // 144 (bits shifted out are dropped)
    print(!a);                // 55
    let c: i8 = -128;
    print(c);                 // -128
    let d = u16(300);         // conversion from int: panics if out of range
    print(to_int(d) + 1);     // 301: converting back
    let e: u64 = !0;
    print(e);                 // 18446744073709551615
    let xs: [u8] = [104, 105];
    print(xs);                // [104, 105]
}
```

- Different integer types don't mix: `u8 + int` is an error. You convert explicitly: `u8(x)`, `i32(x)`, ... and `to_int(x)`. A conversion panics if the value doesn't fit.
- Overflow (`255 + 1` for a `u8`) and going below zero in an unsigned type panic. `-` can't be applied to unsigned types.
- Literals adapt to the expected type: `let b: u8 = 200;`, `x + 1` (if x is a `u8`, so is 1). A literal that doesn't fit is a compile error. Numbers above the `i64` range can only be written where a `u64` is expected: `let m: u64 = 18446744073709551615;`.
- They all implement `Ord`, and work with `min`, `max`, `sort()`, as `Map` keys and with C functions (`extern fn`).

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

The interpolated expression can be of any type; arrays, structs and enums are printed in a readable form. Strings can be used inside the braces too: `"{name.replace("a", "e")}"`.

Escape sequences: `\n` (newline), `\t`, `\r`, `\0`, `\\`, `\"`, `\x41` (an ASCII character, up to `\x7F`) and `\u{1F600}` (any Unicode character).

### Formatting

A format spec can follow the expression after a `:`:

```alang
fn main() {
    let pi = 3.14159;
    print("{pi:.2}");          // 3.14     (2 digits after the point)
    print("[{42:5}]");         // [   42]  (width 5; numbers align right)
    print("[{"ab":5}]");       // [ab   ]  (strings align left)
    print("[{"ab":>5}]");      // [   ab]
    print("[{"ab":*^6}]");     // [**ab**] (centre, fill with '*')
    print("{7:03}");           // 007      (pad with zeros)
    print("{5:+}");            // +5       (always print the sign)
    print("{255:x} {255:X} {5:b} {8:o}");   // ff FF 101 10
}
```

The general form of a spec is `[[fill]align][+][0][width][.precision][kind]`:

| Part | Meaning |
|---|---|
| `<`, `>`, `^` | align left, right or centre; may be preceded by a fill character (`*^9`) |
| `+` | print the sign for positive numbers too |
| `0` | pad to the width with zeros after the sign |
| width | at least this many characters (counted as Unicode characters) |
| `.n` | for floats, `n` digits after the point (rounded) |
| `x`, `X`, `b`, `o` | print integers in hex, upper-case hex, binary or octal |

Width works for any type; a struct or an array is turned into text first and then aligned.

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

There are ready-made methods for working with lines and words too:

```alang
fn main() {
    let text = "name: Ada\nage: 36\n";
    for line in text.lines() {
        if let Some((k, v)) = line.split_once(": ") {
            print("{k} = {v}");
        }
    }
    print("  one  two three ".split_whitespace());  // ["one", "two", "three"]
    print("report.txt".strip_suffix(".txt"));       // Some("report")
    print("a/b/c".rfind("/"));                      // Some(3)
    print("çiğ".char_count());                      // 3 (len() is 5 bytes)
}
```

Things to know about strings:

- `len()` and `substr()` work with **byte** positions. Non-ASCII characters take more than one byte in UTF-8. Use `chars()` to work character by character.
- `upper()` and `lower()` convert letters of every alphabet (`"ışık".upper()` is `"IŞIK"`), using Unicode's one-to-one mappings: a letter whose uppercase is several letters (`ß`) stays as it is. The conversion doesn't depend on the language: `i` becomes `I`, not the Turkish `İ`.
- Strings are immutable. Methods return new strings.

Strings can be compared with `==`, `!=`, `<` and `>`; `<` and `>` compare in lexicographic order.

### Bytes and character codes

```alang
fn main() {
    let s = "aé";
    print(s.byte(0));          // 97: the value of byte i (0-255)
    print(chr(233));           // "é": the character for a Unicode code point
    print(from_byte(65));      // "A": a one-byte string
}
```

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

`if` can also produce a **value**. The last line of each branch is an expression written without a semicolon, and it is that branch's value:

```alang
fn main() {
    let score = 75;
    let grade = if score >= 90 { "AA" } else if score >= 70 { "BB" } else { "CC" };
    print(grade);                       // BB
    let magnitude = if score < 0 { -score } else { score };
    print("{magnitude} {if magnitude > 50 { "passed" } else { "failed" }}");
}
```

An `if` used as a value must have an `else` branch, and the branches must have the same type. Instead of producing a value, a branch may leave with `return`, `break`, `continue` or `panic(...)`:

```alang
fn first_negative(xs: [int]) -> int {
    for x in xs {
        let n = if x < 0 { x } else { continue };
        return n;
    }
    return 0;
}

fn main() {
    print(first_negative([3, -2, -5])); // -2
    let total = {
        let a = 2;
        let b = 3;
        a * b                           // a block expression: the last line is the block's value
    };
    print(total);                       // 6
}
```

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

`write` is like `print` but doesn't add a newline. To include the upper bound write `a..=b`: `for i in 1..=10` runs from 1 to 10.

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

An infinite loop is written `loop { ... }` (the same as `while true { ... }`) and exited with `break` or `return`:

```alang
fn main() {
    var n = 1;
    loop {
        n *= 2;
        if n > 100 {
            break;
        }
    }
    print(n);    // 128
}
```

In nested loops you can give the outer loop a label and jump straight to it with `break 'label;` or `continue 'label;`:

```alang
fn main() {
    let grid = [[1, 2], [3, 4], [5, 6]];
    'search: for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] == 4 {
                print("found: {i}, {j}");    // found: 1, 1
                break 'search;               // leave both loops
            }
        }
    }
}
```

A label is a name starting with `'`, written as `'name:` in front of `while`, `loop` or `for`.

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

### Shorthand and update syntax

When a variable has the same name as a field, you can write just `name` instead of `name: name`. `..base` copies the fields you didn't give from another value (it goes last):

```alang
struct Settings {
    name: str,
    size: int,
    color: bool,
}

fn main() {
    let name = "report";
    let s = Settings { name, size: 10, color: false };   // name: name
    let b = Settings { size: 12, ..s };                  // name and color from s
    print(b);    // Settings { name: "report", size: 12, color: false }
    print(s);    // s is unchanged
}
```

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

### Tuples

Tuples group a few values that aren't worth naming. Their type is written like `(int, str)`; elements are reached with `.0`, `.1`, ...:

```alang
fn divide(a: int, b: int) -> (int, int) {
    return (a / b, a % b);
}

fn main() {
    let t = (1, "one", true);
    print(t);                      // (1, "one", true)
    print(t.1);                    // one
    let (q, r) = divide(17, 5);    // destructuring
    print("{q} rem {r}");          // 3 rem 2
    match divide(9, 3) {
        (n, 0) => print("exact: {n}"),
        (n, k) => print("{n} rem {k}"),
    }
    for (i, x) in ["a", "b"].enumerate() {
        print("{i}={x}");          // 0=a, 1=b
    }
    var pairs = [(2, "b"), (1, "z"), (1, "a")];
    pairs.sort();                  // compared element by element
    print(pairs);                  // [(1, "a"), (1, "z"), (2, "b")]
}
```

- Tuples have 2 to 8 elements and, like other values, are copied, compared (`==`, `<`) and hashed; they can be `Map` keys.
- `let (a, b) = ...;`, `var (a, b) = ...;` and `for (a, b) in ...` destructure; nested tuples and `_` are allowed. Tuple patterns (`(n, 0)`) work in `match`, `if let` and `let ... else`.
- Arrays' `enumerate()` and `zip(other)` methods and `Map`'s `items()` method return arrays of tuples. `for (k, v) in m` loops over `m.items()` directly, and `for x in s` walks the elements of a `Set`.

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

- Variants are written `Shape::Circle(1.0)`, or simply `Circle(1.0)`. If several enums have a variant with that name, the short form picks the expected type's enum when it is known (a return type, a type annotation, a parameter); otherwise you are asked to write the full name.
- `match` compares a value against patterns. The first matching arm runs.
- An arm body can be a single statement (`=> return x,`) or a braced block (`=> { ... }`).
- `match` can also produce a value; each arm's value is its (last) expression:

```alang
enum Dir {
    North,
    South,
    East,
    West,
}

fn main() {
    let d = East;
    let degrees = match d {
        North => 0,
        East => 90,
        South => 180,
        West => {
            let full = 360;
            full - 90
        }
    };
    print(degrees);                     // 90
}
```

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
| `1..=5`, `0..10` | integer range (`..=` includes the upper bound, `..` excludes it) |
| `(p1, p2)` | tuple pattern |

A `match` on `int` or `str` needs a `_` arm (ranges are finite too). The compiler looks inside nested patterns: with arms `Some(0)` and `None` but no `Some(_)`, the error names exactly the missing pattern.

### Guards and ranges

An arm can be followed by `if CONDITION`; the arm is chosen only when the pattern matches **and** the condition is true. The condition can use the variables the pattern binds:

```alang
fn grade(p: int) -> str {
    return match p {
        90..=100 => "AA",
        80..90 => "BA",          // 80..89
        50..=79 => "pass",
        n if n < 0 => "invalid",
        _ => "fail",
    };
}

fn main() {
    let x: Option<int> = Some(4);
    match x {
        Some(n) if n % 2 == 0 => print("even {n}"),
        Some(n) => print("odd {n}"),
        None => print("none"),
    }
    print(grade(85));
}
```

Guarded arms don't count towards exhaustiveness: the compiler can't know when the condition holds, so an unguarded arm (or `_`) is still required.

### Array patterns

Arrays can be taken apart with patterns too. `[a, b]` matches an array of exactly two elements; `..` skips the elements in between, and `..name` binds them to a new array:

```alang
fn sum(xs: [int]) -> int {
    return match xs {
        [] => 0,
        [first, ..rest] => first + sum(rest),
    };
}

fn command(args: [str]) -> str {
    return match args {
        ["help"] | ["-h"] => "usage: prog <command>",
        ["add", name] => "adding: {name}",
        [first, .., last] if first == last => "same ends",
        [c, ..] => "unknown command: {c}",
        [] => "no command",
    };
}

fn main() {
    print(sum([1, 2, 3]));        // 6
    print(command(["add", "apple"]));
    let [first, ..] = [10, 20, 30] else { return; };
    print(first);                 // 10
}
```

The compiler checks the exhaustiveness of array patterns by length: for `sum` above, `[]` and `[first, ..rest]` cover every array. In the `[first, ..rest]` arm `rest` is a copy of the elements; for large arrays a loop or indexing is faster.

### Recursive enums

An enum can contain itself, so trees, lists and expression trees are written directly:

```alang
enum Expr {
    Num(int),
    Add(Expr, Expr),
    Mul(Expr, Expr),
}

fn eval(e: Expr) -> int {
    return match e {
        Num(n) => n,
        Add(a, b) => eval(a) + eval(b),
        Mul(a, b) => eval(a) * eval(b),
    };
}

struct Cell {
    value: int,
    next: Option<Cell>,         // linked list: the cycle goes through Option
}

fn main() {
    let e = Add(Num(2), Mul(Num(3), Num(4)));
    print(eval(e));             // 14
    let l = Cell { value: 1, next: Some(Cell { value: 2, next: None }) };
    print(l.next);              // Some(Cell { value: 2, next: None })
}
```

The compiler stores such enums on the heap as reference-counted nodes, so copying them is cheap. A type that contains itself only through structs (`struct A { b: B }`, `struct B { a: A }`) would have infinite size and is an error.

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
| `unwrap_or(default)`, `unwrap_or_else(f)` | `unwrap_or(default)`, `unwrap_or_else(f)` |
| `map(f)`: transforms the value if present | `map(f)`: transforms the success value |
| `and_then(f)`: `f` returns an Option too | `and_then(f)`: `f` returns a Result too |
| `filter(f)`, `or(o)`, `or_else(f)`, `is_some_and(f)` | `map_err(f)`, `or_else(f)`, `is_ok_and(f)` |
| `ok_or(err)`: converts to `Result<T, E>` | `ok()`, `err()`: convert to `Option` |

> `unwrap()` means "this cannot fail". If you're not sure, use `match`, `unwrap_or` or `?`.

Combinators chain small steps without writing a `match`:

```alang
fn age(s: str) -> Result<int, str> {
    return parse_int(s.trim())
        .ok_or("not a number: '{s}'")
        .and_then(fn(n) => if n >= 0 { Ok(n) } else { Err("negative age") });
}

fn main() {
    print(age(" 42 "));                                    // Ok(42)
    print(age("-1"));                                      // Err("negative age")
    print(age("x").map_err(fn(e) => "invalid: {e}"));      // Err("invalid: not a number: 'x'")
    print(age("7").map(fn(n) => n + 1).unwrap_or(0));      // 8
}
```

### let ... else

To unpack a value with a pattern and leave the function (or loop) when it doesn't match, use `let ... else`. The `else` block must end with `return`, `break`, `continue`, `panic` or `exit`; names bound by the pattern are available in the rest of the block:

```alang
fn find_age(line: str) -> Result<int, str> {
    let Some(i) = line.find("=") else {
        return Err("no '=': {line}");
    };
    let Some(age) = parse_int(line.substr(i + 1, line.len())) else {
        return Err("not a number");
    };
    return Ok(age);
}

fn main() {
    print(find_age("age=36"));
    print(find_age("age"));
}
```

### if let and while let

When you only care about one pattern, `if let` is shorter than `match`. `while let` loops for as long as the pattern matches:

```alang
fn take(inout xs: [int]) -> Option<int> {
    if xs.len() == 0 {
        return None;
    }
    return Some(xs.pop());
}

fn main() {
    let x: Option<int> = Some(4);
    if let Some(v) = x {
        print(v * 10);                                  // 40
    } else {
        print("none");
    }
    let n = if let Some(v) = x { v + 1 } else { 0 };    // also works as an expression
    print(n);                                           // 5
    var stack = [1, 2, 3];
    while let Some(t) = take(&stack) {
        print(t);                                       // 3, 2, 1
    }
}
```

`if let PATTERN = x { A } else { B }` is the same as `match x { PATTERN => A, _ => B }`; `else if let` can be chained.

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

When bounds get long, move them into a `where` clause to keep the signature readable. `where` comes after the return type (after the trait and type names in an impl) and before the body's `{`, and it merges with the bounds inside `<...>`:

```alang
fn describe<K, V>(k: K, v: V) -> str
where
    K: Ord,
    V: Show,
{
    return to_str(k) + " = " + v.show();
}

struct Name {
    s: str,
}

impl Show for Name {
    fn show(self) -> str {
        return self.s;
    }
}

struct Box<T> {
    v: T,
}

impl<T> Show for Box<T> where T: Show {
    fn show(self) -> str {
        return "Box(" + self.v.show() + ")";
    }
}

fn main() {
    print(describe(1, Box { v: Name { s: "a" } }));   // 1 = Box(a)
}
```

`where` is not a keyword; it can still be used as a variable name.

If a type parameter is used by a single parameter only, you can skip naming it and write `impl Trait`. `fn f(x: impl Shape)` means the same as `fn f<T: Shape>(x: T)`; each `impl` is a separate (unnamed) type parameter, so two `impl Show` parameters can take different types:

```alang
fn side_by_side(a: impl Show, b: impl Show) -> str {
    return a.show() + " " + b.show();
}

fn sum(it: impl Iterator<int>) -> int {
    return it.fold(0, fn(t, x) => t + x);
}

fn main() {
    print(sum(range(1, 5)));   // 10
}
```

`impl Trait` can only be the outermost part of a parameter type (`[impl Show]` is invalid), and it cannot be used as a return type.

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

### Operator overloading

The operators `+`, `-`, `*`, `/`, `%` and unary `-` can be defined for your own types. Implement the prelude traits `Add`, `Sub`, `Mul`, `Div`, `Rem` and `Neg`; `a + b` becomes `a.add(b)` and `-a` becomes `a.neg()`:

```alang
struct Vec2 {
    x: float,
    y: float,
}

impl Add for Vec2 {
    fn add(self, o: Vec2) -> Vec2 {
        return Vec2 { x: self.x + o.x, y: self.y + o.y };
    }
}

impl Neg for Vec2 {
    fn neg(self) -> Vec2 {
        return Vec2 { x: -self.x, y: -self.y };
    }
}

fn total<T: Add>(xs: [T], start: T) -> T {
    var s = start;
    for x in xs {
        s += x;              // s = s.add(x)
    }
    return s;
}

fn main() {
    let a = Vec2 { x: 1.0, y: 2.0 };
    var b = a + a;
    b += -a;
    print("{b.x} {b.y}");                // 1.0 2.0
    print(total([1, 2, 3], 0));          // 6: int implements Add too
    print(total(["a", "b"], ">"));       // >ab
}
```

The number types (`int`, `i8`…`u64`, `float`) implement all of these traits and `str` implements `Add`, so a bound such as `T: Add` lets one generic function work for numbers and your own types alike. Compound assignments such as `+=` and `-=` use the same methods. Both operands must have the same type, and so does the result.

### Iterators

Any type with a method `next(inout self) -> Option<T>` can be used in a `for` loop: the loop calls `next()` each time round and stops at `None`. The prelude trait `Iterator<T>` lets generic code use that method as a bound and adds ready-made `collect()` and `count()` methods:

```alang
struct Down {
    n: int,
}

impl Iterator<int> for Down {
    fn next(inout self) -> Option<int> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        return Some(self.n + 1);
    }
}

fn total<I: Iterator<int>>(it: I) -> int {
    var t = 0;
    for x in it {
        t += x;
    }
    return t;
}

fn main() {
    for x in Down::new(3) {
        write("{x} ");               // 3 2 1
    }
    print("");
    print(total(Down::new(4)));      // 10
    print(Down::new(2).collect());   // [2, 1]
}

impl Down {
    fn new(n: int) -> Down {
        return Down { n: n };
    }
}
```

`for` walks a copy of the iterator (value semantics): the original variable is unchanged after the loop. Infinite iterators are fine too; leave the loop with `break`.

### Lazy iterator chains

Every type that implements `Iterator<T>` also gets **adapters** that return a new iterator without producing any elements: `map`, `filter`, `take`, `skip`, `take_while`, `enumerate`, `zip`, `chain`. Elements are produced only when asked for (`for`, `collect`, `fold`...), so adapters work with infinite iterators too. `xs.iter()` iterates over an array, `range(a, b)` over integers, and `iterate(seed, f)` over the infinite sequence `seed, f(seed), ...`:

```alang
fn main() {
    let xs = [5, 3, 8, 1, 9, 2];
    print(xs.iter().filter(fn(x) => x > 2).map(fn(x) => x * 10).collect());   // [50, 30, 80, 90]
    print(iterate(1, fn(x) => x * 2).take(6).collect());                       // [1, 2, 4, 8, 16, 32]
    print(range(1, 100).take_while(fn(x) => x * x < 30).collect());            // [1, 2, 3, 4, 5]
    for (i, s) in ["a", "b"].iter().enumerate() {
        print("{i}: {s}");
    }
    print(range(1, 11).fold(0, fn(acc, x) => acc + x));                        // 55
    print(range(0, 1000000).filter(fn(x) => x % 3 == 0).count());              // 333334
}
```

Consumers read the iterator to the end (or until the answer is known): `collect`, `count`, `fold`, `each`, `any`, `all`, `find`, `position`, `nth`, `last`. The array methods `map`/`filter`, on the other hand, build a new array right away; they suit single steps, while iterators suit long chains and infinite sources.

Trait methods can take their own type parameters (`fn map<V>(self, f: fn(T) -> V) -> ...`). Such generic methods can't be called through `dyn`, because separate code is generated for each type argument.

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

### Supertraits

A trait can require other traits: with `trait Greeter: Named + Show`, every type that implements `Greeter` must also implement `Named` and `Show`. In return, generic code bounded by `T: Greeter` can call the supertraits' methods too:

```alang
trait Named {
    fn name(self) -> str;
}

trait Greeter: Named {
    fn greet(self) -> str {
        return "hello {self.name()}";
    }
}

struct Person {
    first: str,
}

impl Named for Person {
    fn name(self) -> str {
        return self.first;
    }
}

impl Greeter for Person {}

fn introduce<T: Greeter>(x: T) {
    print("{x.greet()} ({x.name()})");
}

fn main() {
    introduce(Person { first: "Ada" });   // hello Ada (Ada)
}
```

If you forget `impl Named for Person`, the compiler tells you. A chain of supertraits cannot form a cycle.

### Trait objects: dyn

Generics produce separate code for each type. That is fast, but every element of an array must have the same type. To keep different types in one place, use a **trait object**: `dyn Shape` is a value of *any* type that implements `Shape`. The method to call is picked at run time from the value's real type (dynamic dispatch):

```alang
trait Shape {
    fn area(self) -> float;
    fn name(self) -> str;
}

struct Circle {
    r: float,
}

struct Square {
    a: float,
}

impl Shape for Circle {
    fn area(self) -> float {
        return 3.0 * self.r * self.r;
    }
    fn name(self) -> str {
        return "circle";
    }
}

impl Shape for Square {
    fn area(self) -> float {
        return self.a * self.a;
    }
    fn name(self) -> str {
        return "square";
    }
}

fn total(xs: [dyn Shape]) -> float {
    var t = 0.0;
    for s in xs {
        t = t + s.area();
    }
    return t;
}

fn main() {
    var shapes: [dyn Shape] = [Circle { r: 1.0 }, Square { a: 2.0 }];
    shapes.push(Square { a: 3.0 });
    for s in shapes {
        print("{s.name()}: {s.area()}");
    }
    print(total(shapes));   // 16.0
    print(shapes[1]);       // Square { a: 2.0 }
}
```

Rules:

- Where the expected type is `dyn T` (a `let`, a function argument, an array element, a struct field, a `return`), a value whose type implements `T` is converted automatically.
- Through a `dyn T` you can call the methods of `T` and of its supertraits. Only methods that take `self` and don't mention `Self` anywhere else in their signature can be called this way. Static methods, `inout self` methods and methods returning `Self` cannot.
- A `dyn T` value can be copied, compared, printed, used as a `Map` key and passed to tasks (`spawn`) like any other value. `==` is true when both the real types and the values are equal.
- A `dyn Shape` also satisfies a generic `T: Shape` bound.

Which one should you pick? Use an **enum** when the set of types is fixed and yours, a **generic** when speed matters, and **dyn** when new types must be addable from outside.

### Generic traits

Traits can take type parameters too. `Convert<T>` behaves like a separate trait for each `T`, so a type can implement the same generic trait several times with different arguments:

```alang
trait Convert<T> {
    fn convert(self) -> T;
}

trait From<T> {
    fn from(x: T) -> Self;
}

struct Meters {
    v: float,
}

impl Convert<str> for Meters {
    fn convert(self) -> str {
        return "{self.v} m";
    }
}

impl Convert<float> for Meters {
    fn convert(self) -> float {
        return self.v;
    }
}

impl From<int> for Meters {
    fn from(x: int) -> Meters {
        return Meters { v: to_float(x) };
    }
}

impl From<str> for Meters {
    fn from(x: str) -> Meters {
        return Meters { v: to_float(x.len()) };
    }
}

fn label<T: Convert<str>>(x: T) -> str {
    return "[" + x.convert() + "]";
}

fn main() {
    let m = Meters { v: 2.5 };
    let s: str = m.convert();       // the expected type picks the impl
    let f: float = m.convert();
    print(s);                       // 2.5 m
    print(f + 1.0);                 // 3.5
    print(Meters::from(3));         // the argument type picks: Meters { v: 3.0 }
    print(Meters::from("abcd"));    // Meters { v: 4.0 }
    print(label(m));                // [2.5 m]
}
```

- The impl to call is picked by the argument types first and, if that isn't enough, by the expected result type. If neither decides, the compiler reports the call as ambiguous and asks for a type annotation.
- Arguments are written in bounds, in `dyn` and in supertraits: `T: Convert<str>`, `dyn Convert<str>`, `trait Counter<T>: Source<T>`.
- A generic trait can't be used without arguments (`T: Convert` is an error).
- In an `impl` header, the trait arguments may contain the impl's type parameters. Such an impl applies to every type that fits:

```alang
trait Source<T> {
    fn get(self) -> T;
    fn twice(self) -> [T] {
        return [self.get(), self.get()];
    }
}

struct Holder<T> {
    v: T,
}

impl<T> Source<T> for Holder<T> {
    fn get(self) -> T {
        return self.v;
    }
}

fn plus_one<S: Source<int>>(s: S) -> int {
    return s.get() + 1;
}

fn main() {
    let h = Holder { v: 5 };
    print(h.twice());                   // [5, 5]
    print(plus_one(h));                 // 6: Holder<int> implements Source<int>
    let d: dyn Source<str> = Holder { v: "a" };
    print(d.get());                     // a
}
```

- In bounds, trait arguments may contain the function's type parameters. `T` is then inferred from the trait the given type implements:

```alang
trait Source<T> {
    fn get(self) -> T;
}

struct Holder<T> {
    v: T,
}

impl<T> Source<T> for Holder<T> {
    fn get(self) -> T {
        return self.v;
    }
}

fn pull<T, S: Source<T>>(s: S) -> [T] {
    return [s.get(), s.get()];
}

fn main() {
    print(pull(Holder { v: 5 }));      // [5, 5]: S = Holder<int>, so T = int
    print(pull(Holder { v: "a" }));    // ["a", "a"]
}
```

- If the type implements the same trait with several arguments, `T` is taken from the result's type annotation (`let x: int = pull(s);`); without one, the compiler asks for it.
- In `dyn` types, trait arguments must be concrete: write `dyn Source<int>`, not `dyn Source<T>`.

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

- In block form (`{ ... }`), the return type can be written with `->`. If the block's last line is an expression without a semicolon, that is the closure's value: `fn(x: int) { let y = x * x; y + 1 }`. If you leave the return type out, it is inferred from the first `return` statement or from that last expression. If the last line ends with `;`, the closure returns nothing.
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
hata: 'counter' kapanış tarafından yakalandı; kapanışlar değerleri kopyalayarak yakalar ve bu kopyalar değiştirilemez (paylaşılan, değiştirilebilir bir değer için Shared::new(...) kullanın)
      ('counter' is captured by a closure; closures capture values by copy and those copies can't be changed (use Shared::new(...) for a shared, changeable value))
```

If you need changing state, the cleanest way is usually to pass the value in as a parameter and return the new value (`fold` does this for you). When the state really has to live with the closure, use `Shared<T>`. A `Shared<T>` is a **handle**: its copies (including the ones closures capture) all refer to the same value. `get()` returns a copy of the value, `set(v)` replaces it, and `update(f)` replaces it with `f(value)` in one step and returns the new value:

```alang
fn make_counter() -> fn() -> int {
    let n = Shared::new(0);
    return fn() => n.update(fn(x) => x + 1);
}

fn main() {
    let c = make_counter();
    c();
    c();
    print(c());               // 3

    let log: Shared<[str]> = Shared::new([]);
    let write = fn(s: str) {
        log.update(fn(l) {
            var m = l;
            m.push(s);
            m
        });
    };
    write("started");
    write("done");
    print(log.get());         // ["started", "done"]
}
```

The value stays inside the cell and only copies come out, so dangling references still can't happen. Every operation takes a lock, so a `Shared` can also be shared safely between tasks (chapter 22). The function passed to `update` must not touch the same cell; if it does, it deadlocks.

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
| `enumerate()` | `(index, element)` pairs (`[(int, T)]`) |
| `zip(other)` | Pairs up the elements of two arrays (`[(T, U)]`); stops at the shorter one |

There are helpers that take no closure too:

```alang
fn main() {
    let xs = [4, 1, 7, 3];
    print(xs.sum());                       // 15
    print(xs.max());                       // Some(7)
    print(xs.sorted());                    // [1, 3, 4, 7] (xs is unchanged)
    print(xs.first());                     // Some(4)
    print([1, 2, 3, 4, 5].chunks(2));      // [[1, 2], [3, 4], [5]]
    print([1, 2, 3].windows(2));           // [[1, 2], [2, 3]]
    print([1, 1, 2, 1].dedup());           // [1, 2, 1]
    print([3, 1, 3, 2].unique());          // [3, 1, 2]
    print(xs.take(2));                     // [4, 1]
    print(xs.skip(3));                     // [3]
    print([[1, 2], [3]].flatten());        // [1, 2, 3]
}
```

Methods that take a key function are useful too:

```alang
struct Person {
    name: str,
    age: int,
}

fn main() {
    var ps = [Person { name: "Ali", age: 30 }, Person { name: "Can", age: 20 }];
    ps.sort_by_key(fn(p) => p.age);                                // by age (stable)
    print(ps.map(fn(p) => p.name));                                // ["Can", "Ali"]
    print(ps.max_by_key(fn(p) => p.age).map(fn(p) => p.name));     // Some("Ali")

    let (even, odd) = [1, 2, 3, 4].partition(fn(x) => x % 2 == 0);
    print(even);                                                   // [2, 4]
    print(odd);                                                    // [1, 3]
    print([1, 2].flat_map(fn(x) => [x, x]));                       // [1, 1, 2, 2]
    print(["pear", "plum", "apple"].group_by(fn(s) => s.len()));   // {4: ["pear", "plum"], 5: ["apple"]}
}
```

`min`, `max`, `sorted` and `binary_search` need the elements to implement `Ord`; `sum` needs `Add` and `Zero` (every number type implements them, and you can implement them for your own types).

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
- Order doesn't affect equality: two maps with the same entries (and two sets with the same elements) are equal with `==`.
- Other methods: `is_empty()`, `clear()`, `values()`, `items()`, `extend(other)`.

There are also ready-made methods for counting and filtering:

```alang
fn main() {
    var count: Map<str, int> = Map::new();
    for w in "apple pear apple".split(" ") {
        count.update(w, 0, fn(n) => n + 1);   // starts from 0 if missing
    }
    print(count);                              // {"apple": 2, "pear": 1}

    var m = Map::from([("a", 1), ("b", 2), ("c", 3)]);
    m.retain(fn(k, v) => v % 2 == 1);          // keep only odd values
    print(m);                                  // {"a": 1, "c": 3}
    print(m.map_values(fn(v) => v * 10));      // {"a": 10, "c": 30}
}
```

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

Methods: `Set::new()`, `Set::from(array)`, `len()`, `is_empty()`, `has(x)`, `add(x)`, `remove(x)` (returns `true` if the element was there), `clear()` and `items()`. Set operations return a new set:

```alang
fn main() {
    let a = Set::from([1, 2, 3]);
    let b = Set::from([2, 3, 4]);
    print(a.union(b));          // {1, 2, 3, 4}
    print(a.intersection(b));   // {2, 3}
    print(a.difference(b));     // {1}
    print(Set::from([2]).is_subset(a));   // true
}
```

---

## 15. Modules

You can split a program across several files. `import` makes the definitions marked `pub` in the named file (functions, types, traits, constants) available:

```text
// geometry.al
pub const PI: float = 3.141592653589793;

pub struct Circle { pub r: float }

impl Circle {
    pub fn area(self) -> float { return PI * self.r * self.r; }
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
- Names imported this way share one namespace; two such files can't define functions with the same name.

### Namespaces: import ... as

To keep names from clashing in large programs and packages, import the module under a name. Its names are then reached with the `name::` prefix:

```text
// main.al
import "geometry.al" as geo;

struct Circle { diameter: int }   // doesn't clash with Circle in geometry.al

fn main() {
    let c = geo::Circle { r: 2.0 };
    print(c.area());
    print(geo::PI);
    let s: [geo::Circle] = [c];
    print(s.len());
}
```

- Functions are written `geo::f(...)`, types `geo::Type`, static methods `geo::Type::new()`, variants `geo::Variant` or `geo::Enum::Variant`, traits `geo::Trait` and constants `geo::CONST`. These forms also work in patterns (`geo::Empty => ...`).
- Methods belong to their types, so `c.area()` needs no prefix.
- The names of a module imported with `as` aren't visible without the prefix in the importing file. The module itself uses its own names without a prefix.
- Module names start with a lowercase letter. The same file can be imported several times under different names; it is still loaded once.
- The standard library and packages can be imported this way too: `import "std/json" as json;`, `import "sqlite" as sql;`.
- Printed values don't show the module prefix (`Circle { r: 2.0 }`); error messages do (`geo::Circle`).

### Visibility: pub

Definitions in a file are **private** by default: they can only be used in that file. Put `pub` in front of the ones other files need. This way a module can hide its helper functions and internal types and expose only its interface:

```text
// counter.al
pub struct Counter { value: int }

impl Counter {
    pub fn new() -> Counter { return Counter { value: 0 }; }
    pub fn bump(self) -> Counter { return Counter { value: step(self.value) }; }
    fn reset(self) -> Counter { return Counter { value: 0 }; }   // private method
}

fn step(x: int) -> int { return x + 1; }                        // private function
```

```text
// main.al
import "counter.al" as c;

fn main() {
    let k = c::Counter::new().bump();
    print(k);
    // c::step(1)  →  error: 'c::step' is private ...
}
```

- `pub` can be written on `fn`, `struct`, `enum`, `trait`, `const` and on methods in `impl` blocks (`pub fn`).
- The variants of a `pub` enum are visible too. Struct fields need their own `pub`: `pub struct Account { pub name: str, balance: int }`. A private field can't be read or changed from another file, and the struct can't be built there with `Account { ... }`; values are created through a `pub` function of the module (`Account::new(...)`). This lets a module protect its type's invariants.
- Methods in `impl Trait for Type` blocks don't take `pub`: they are as visible as the trait. Methods of a private trait can't be called from another file.
- The rule applies to every imported file, with or without `as`. Single-file programs don't need `pub`.
- A module's `pub` generic function may use its private helpers inside, and it works with the calling file's own private types.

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
alang test file.al             # run the test_ functions (chapter 23)
alang fmt file.al              # format the code (--check: only check)
alang doc file.al -o api.html  # generate API docs from comments
alang lsp                      # language server (for editors)
alang new name / add / remove / fetch / update   # projects and packages (chapter 20)
alang version
```

### Generating documentation

`alang doc` builds API documentation from the comments in your source. The `//` lines directly above an item (function, type, trait, constant, method) are its description; a comment block at the top of the file followed by a blank line describes the module. Comment lines indented by four spaces (or lines between ```` ``` ```` fences) are shown as code examples:

```alang
// Geometry helpers.
//
//     let p = Point { x: 3.0, y: 4.0 };
//     print(p.length());   // 5.0

// A point in two dimensions.
pub struct Point {
    pub x: float,
    pub y: float,
}

impl Point {
    // Distance from the origin.
    pub fn length(self) -> float {
        return sqrt(self.x * self.x + self.y * self.y);
    }
}

fn main() {}
```

```sh
alang doc geo.al                 # Markdown, to standard output
alang doc geo.al -o api.md       # a Markdown file
alang doc -o api.html            # the whole project, as a single HTML page
alang doc std/json               # docs for a standard library module
```

Only `pub` items (and the `pub` fields of structs) are documented; `--all` shows everything. Local files imported by the entry file (`import "geo.al";`) are added to the same document. A type's methods are listed under it, and the traits it implements on an "Implements" line.

### Reading error messages

Messages are in Turkish by default; `--lang en` (or `ALANG_LANG=en`) switches them to English:

```text
$ alang --lang en check program.al
error: 'x' cannot be changed; declare it with 'var' to change it ('inout' for parameters)
 --> program.al:3:5
  |
3 |     x = 2;
  |     ^
```

Each error shows the file name, line and column, the source line, and a caret pointing at the exact spot. The compiler reports several errors at once (the first error in each function). When you write an undefined variable, function, type, field, method or variant name and a similar name exists, it is suggested:

```text
error: undefined variable 'totla'; did you mean 'total'?
```

The compiler gives a **warning** for local variables that are never used (`let`, `for` variables, pattern names); warnings don't stop the build. If you don't use a variable on purpose, start its name with `_` (`for _i in 0..3`). In the editor, warnings are underlined in yellow.

```text
warning: variable 'result' is never used (if that is intended, name it '_result')
```

### Editor support

`alang lsp` is a language server that speaks the Language Server Protocol. The extension in `editors/vscode` starts it automatically and provides:

- **Errors as you type:** compiler errors get a red squiggle; no need to save.
- **Hover:** a variable's type, a function's signature, a struct's fields.
- **Go to definition** (F12 or Cmd/Ctrl+click): also into imported files and the prelude.
- **Document symbols** (Cmd/Ctrl+Shift+O) and **completion**.
- **Formatting** (Shift+Alt+F): the same as `alang fmt`.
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

- `ALANG_LANG`: message language, `tr` (the default) or `en`. Compiler errors, command output and panic messages switch to English. `--lang en` on the command line does the same:

```sh
alang --lang en check program.al
# error: type mismatch: expected 'int', found 'bool'
```

The program's own data does not change: strings you write in `panic("...")` and strings that libraries return in `Err(...)` (JSON parse errors, for example) stay as they are, so a program never behaves differently depending on the environment. In the VS Code extension the language is chosen with the `alang.language` setting (`auto` follows the editor's language); the playground uses the language of the page.

---

## 19. The standard library: networking, HTTP, JSON, processes, files

Besides the built-ins every program has, the compiler ships with modules that are loaded only when you `import` them:

| Module | Contents |
|---|---|
| `std/net` | TCP client and server (`TcpStream`, `TcpListener`), UDP (`UdpSocket`), DNS (`resolve`) |
| `std/http` | HTTP client (`http_get`, `http_post`, `http_request`), HTTP server (`HttpServer`), URL helpers |
| `std/json` | JSON parsing and generation (`json_parse`, `Json`) |
| `std/process` | running other programs (`run_process`), environment variables (`env_var`), waiting (`sleep_ms`) |
| `std/fs` | directories and file information (`create_dir`, `list_dir`, `path_exists`, `remove_path`...) |

### JSON

```alang
import "std/json";

fn main() {
    let v = json_parse("{{\"name\": \"Ada\", \"langs\": [\"tr\", \"en\"]}}").unwrap();
    print(v.get("name").unwrap().as_str().unwrap());   // Ada
    print(v.get("langs").unwrap().len());              // 2

    let reply = json_object()
        .with("ok", Bool(true))
        .with("count", Num(3.0))
        .with("list", json_array().push(Str("a")));
    print(reply);            // {"ok":true,"count":3,"list":["a"]}
    print(reply.pretty());   // indented
}
```

`Json` is an enum: `Null`, `Bool(bool)`, `Num(float)`, `Str(str)`, `Arr([Json])`, `Obj([JsonField])`, so you can also take values apart with `match`. Note that braces inside a string literal are written `{{` and `}}`.

### HTTP client

```alang
import "std/http";

fn main() {
    match http_get("https://example.com/") {
        Ok(r) => {
            print(r.status);                                   // 200
            print(r.header("content-type").unwrap_or("?"));
            print(r.body.len());
        }
        Err(e) => print("request failed: {e}"),
    }
}
```

- `http_get(url)` follows redirects (up to 5); `http_post(url, content_type, body)` and `http_request(method, url, headers, body)` don't.
- A response has `status`, `reason`, `headers` (a `Map<str, str>` with lowercase keys) and `body`, plus the `header(name)` and `ok()` methods.
- `http://` URLs are requested directly over TCP. For `https://` URLs the system's `curl` program is used; curl comes with macOS, Windows 10 and later, and most Linux distributions.

### HTTP server

```alang
import "std/http";

fn handle(r: HttpRequest) -> HttpResponse {
    if r.path == "/" {
        let name = r.param("name").unwrap_or("world");
        return HttpResponse::html(200, "<h1>Hello, {name}!</h1>");
    }
    return HttpResponse::text(404, "not found");
}

fn main() {
    let server = HttpServer::bind("127.0.0.1", 8080).unwrap();
    print("open http://127.0.0.1:{server.port()}/?name=alang");
    server.serve(handle);
}
```

`serve` handles requests one after another, forever; `handle_one` handles a single request. A request has `method`, `path`, `query`, `headers`, `body` and `peer`; `param(name)` returns a query parameter and `form(name)` a field of a form body. Build responses with `HttpResponse::text`, `html`, `json`, `new` and `with_header`.

### TCP and UDP

```alang
import "std/net";

fn main() {
    let listener = TcpListener::bind("127.0.0.1", 0).unwrap();   // 0: any free port
    var client = TcpStream::connect("127.0.0.1", listener.port()).unwrap();
    var conn = listener.accept().unwrap();

    client.write("hello\n").unwrap();
    print(conn.read_line().unwrap());   // hello

    client.close();
    conn.close();
    listener.close();
}
```

- `TcpStream`: `connect`, `connect_timeout`, `write`, `read(n)`, `read_line`, `read_exact(n)`, `read_all`, `set_timeout(ms)`, `peer`, `local_port`, `close`.
- `TcpListener`: `bind(host, port)`, `accept`, `port`, `close`. The host `"127.0.0.1"` listens on this machine only, `"0.0.0.0"` on all network interfaces.
- `UdpSocket`: `bind`, `send_to(host, port, data)`, `recv_from(n)` (returns `UdpPacket { data, from }`), `set_timeout`, `port`, `close`.
- `resolve("example.com")` returns the addresses.
- Connections are not closed automatically; call `close()` when you're done. Using a closed connection returns an `Err`, and so does a timeout (`Err("zaman aşımı")`).

### Processes and the environment

```text
import "std/process";

fn main() {
    let r = run_process("git", ["--version"]).unwrap();
    print(r.code);          // exit code
    print(r.stdout);        // standard output
    print(r.stderr);
    let sorted = run_process_input("sort", [], "b\na\n").unwrap();
    print(env_var("HOME").unwrap_or("?"));
    sleep_ms(100);
}
```

The program is looked up on the PATH and run without a shell, so arguments are passed as they are; if you need shell features, run `"sh", ["-c", "..."]`.

### The file system

```alang
import "std/fs";

fn main() {
    create_dir("data/2025").unwrap();               // with parent directories
    write_file(join_path("data/2025", "a.txt"), "one\n").unwrap();
    append_file("data/2025/a.txt", "two\n").unwrap();
    print(list_dir("data/2025").unwrap());          // ["a.txt"]
    print(path_exists("data") && is_dir("data"));
    remove_path("data/2025/a.txt").unwrap();
    remove_path("data/2025").unwrap();              // empty directories only
    remove_path("data").unwrap();
}
```

> `std/json` works in the playground; the networking, process and file system modules aren't available in the browser. The interpreter (`alang interp`) supports all of them.

---

## 20. Projects and packages

Single-file programs need nothing extra. For programs with several files or with dependencies, create a **project**:

```sh
alang new app
cd app
alang run
```

`alang new` creates:

```toml
# alang.toml
[package]
name = "app"
version = "0.1.0"
main = "main.al"

[dependencies]
```

Inside a project directory (or any of its subdirectories) `alang run`, `build`, `check`, `test` and `interp` need no file argument; the file named by `main` is used. `alang build` names the executable after the project.

### Adding dependencies

Packages come from git repositories or local directories:

```sh
alang add sqlite --git https://github.com/ahmetozcan9211/alang --dir packages/sqlite
alang add helpers --git https://github.com/someone/helpers --tag v1.2.0
alang add local --path ../local-package
```

Import a package by its name:

```text
import "sqlite";            // the package's lib.al
import "sqlite/extra.al";   // another file inside the package
```

- Without `--tag`, `--branch` or `--rev`, the repository's default branch is used. `--dir` is the package's directory inside the repository.
- `alang add` adds a line to `alang.toml`, downloads the package and writes its exact commit to the **`alang.lock`** lock file. Commit the lock file: everyone who builds the project gets the same versions.
- Packages are downloaded into a cache (`~/Library/Caches/alang` on macOS, `~/.cache/alang` on Linux, `%LOCALAPPDATA%\alang` on Windows; override with `ALANG_CACHE`). Missing packages are downloaded automatically by `alang run`.
- Dependencies of packages are downloaded too. All names share one namespace, so two different packages can't have the same name.
- Downloading packages requires `git`.

| Command | What it does |
|---|---|
| `alang new <name>` | a new project directory |
| `alang init` | turns the current directory into a project |
| `alang add <name> --git <url> [--tag t \| --branch b \| --rev r] [--dir dir]` | a git dependency |
| `alang add <name> --path <dir>` | a local dependency |
| `alang remove <name>` | removes a dependency |
| `alang fetch` | downloads the versions in the lock file |
| `alang update [name...]` | updates dependencies to their latest versions |

### Writing a package

A package is a directory with a `lib.al` file at its root (and an `alang.toml` next to it if it has dependencies of its own). `lib.al` defines the package's functions, types and traits (put `pub` before the ones meant for users), and may `import` other files. Put the package in a git repository and tag it (`git tag v1.0.0`). See `packages/sqlite` in the repository for an example.

### The SQLite package

`packages/sqlite` in the alang repository lets you use SQLite databases. SQLite is bundled with the package and compiled once on first use (it takes a few seconds; after that the cached build is used).

```text
import "sqlite";

fn main() {
    let db = Db::open("notes.db").unwrap();
    db.exec("CREATE TABLE IF NOT EXISTS person (name TEXT NOT NULL, age INTEGER)").unwrap();
    db.execute("INSERT INTO person VALUES (?, ?)", [Text("Ada"), Int(36)]).unwrap();
    for r in db.query("SELECT name, age FROM person WHERE age > ?", [Int(30)]).unwrap() {
        print("{r.get_str("name").unwrap()}: {r.get_int("age").unwrap()}");
    }
    db.close();
}
```

- `Db::open(path)`, `Db::memory()`; `exec(sql)` runs SQL without parameters (several statements are allowed); `execute(sql, params)` runs one statement with `?` parameters and returns the number of changed rows; `query` returns the rows and `query_one` the first row; `last_insert_id()`, `close()`.
- Parameters and cells are `SqlValue`s: `Null`, `Int(int)`, `Float(float)`, `Text(str)`, `Blob(str)`. Always pass values as `?` parameters; never paste them into the SQL text.
- A `Row` has `get(column)`, `get_int`, `get_float`, `get_str`, `at(i)` and `len()`.

---

## 21. Working with C (FFI)

alang can call functions written in C directly, so you can wrap C libraries in alang packages (the SQLite package is written this way).

```text
extern include "helpers.c";                  // added to the generated code
extern object "math.c" "-DFAST=1";           // compiled separately (flags are optional)
extern lib "m";                              // linked with -lm
extern lib "windows:ws2_32";                 // on Windows only

extern fn square(x: int) -> int;
extern fn greet(name: str) -> str;
extern fn divide(a: int, b: int) -> Result<int, str>;
```

- **`extern fn`** declares a C function; its name is the same as in C. You call it like any other function.
- **`extern include "file.c"`**: the C file is pasted into the generated code. Such files can use alang's runtime types and helpers (`AlStr`, `al_str_c`, `AlBuf`, `T_As`...) and may define their functions `static`.
- **`extern object "file.c" "flags"`**: the C file is compiled separately and linked into the program. The compiled object is cached by content and compiler, which suits large C libraries.
- **`extern lib "name"`** links a system library. A `windows:`, `unix:`, `linux:` or `macos:` prefix links it only on that platform.
- Paths are relative to the directory of the file containing the `extern` line. `"std/handles.c"` adds the standard library's handle table (for handing C objects to the program as `int`s).

Types and their C equivalents:

| alang | C |
|---|---|
| `int` | `int64_t` |
| `float` | `double` |
| `bool` | `bool` |
| `str` (parameter) | `AlStr *` (borrowed; `s->data`, `s->len`; `s->data` is NUL-terminated) |
| `str` (return) | `AlStr *` (new; e.g. `al_str_c("...")`, `al_str_new(p, n)`) |
| `[str]` (parameter) | `T_As *` (may be `NULL` for an empty array; `a->len`, `a->data[i]`) |
| no return value | `void` |
| `Result<T, str>` | `bool f(..., T *out, AlStr **err)`: on success fill `*out` and return `true`; on failure fill `*err` and return `false` |

```text
/* helpers.c */
static AlStr *greet(AlStr *name) {
    AlBuf b = {0};
    al_buf_cstr(&b, "hello, ");
    al_buf_str(&b, name);
    return al_buf_finish(&b);
}
static bool divide(int64_t a, int64_t b, int64_t *out, AlStr **err) {
    if (b == 0) { *err = al_str_c("division by zero"); return false; }
    *out = a / b;
    return true;
}
```

C code is outside alang's safety checks: a faulty C function can crash the program. The interpreter (`alang interp`) and the playground can't run C code; the standard library's C functions are reimplemented in Rust for the interpreter.

---

## 22. Tasks: concurrency

`spawn` runs a function on a separate thread, **at the same time** as the rest of the program, and returns a `Task<T>`. `join()` waits for the task to finish and gives you its result:

```alang
fn fib(n: int) -> int {
    return if n < 2 { n } else { fib(n - 1) + fib(n - 2) };
}

fn main() {
    let a = spawn(fn() => fib(30));
    let b = spawn(fn() => fib(31));
    print(a.join() + b.join());   // both computations run at the same time
}
```

### Why data races can't happen

A task gets **its own copy** of the values it captures. Since alang can't store references, tasks share no variables at all; there is no memory that one task changes while another reads it. So no locks (mutexes) are needed, and a data race can't be written in the language:

```alang
fn main() {
    var list = [1, 2, 3];
    let t = spawn(fn() => {
        var l = list;           // the task's own copy
        l.push(100);
        l
    });
    list.push(4);               // the main program's copy
    print(t.join());            // [1, 2, 3, 100]
    print(list);                // [1, 2, 3, 4]
}
```

Tasks hand their results back with `join()`; that is all the communication there is.

### Many tasks and par_map

```alang
fn main() {
    var tasks: [Task<int>] = [];
    for i in 1..5 {
        tasks.push(spawn(fn() => i * i));
    }
    var total = 0;
    for t in tasks {
        total += t.join();
    }
    print(total);                                    // 30

    // par_map splits the work into as many tasks as there are processors; the order is kept
    let squares = par_map([1, 2, 3, 4, 5, 6], fn(x) => x * x);
    print(squares);                                  // [1, 4, 9, 16, 25, 36]
    print(cpu_count() > 0);                          // the number of processors
}
```

- `spawn(f)`: `f` is a function without parameters (`fn() => ...` or `fn() { ... }`). For a task that returns nothing, `join()` returns nothing too.
- `t.join()` or `t.detach()` may be called **once** per task. `detach()` lets a task go without waiting for it (its result is discarded); when the program ends, unfinished tasks stop too.
- If a task panics, the whole program ends with a `panik: ...` message.
- Lines printed by tasks at the same time don't get mixed up, but which line comes first is not determined.

### Channels

To let tasks send values to each other while they run, use a **channel**. `Chan<T>` is an unbounded queue: values passed to `send` come out of `recv` in the order they were sent. `recv` waits until a value arrives; once the channel has been closed with `close` and is empty, it returns `None`:

```alang
fn main() {
    let jobs: Chan<int> = Chan::new();
    let results: Chan<str> = Chan::new();
    var workers: [Task<void>] = [];
    for _w in 0..3 {
        workers.push(spawn(fn() {
            while true {
                let Some(n) = jobs.recv() else { break };
                results.send("{n} * {n} = {n * n}");
            }
        }));
    }
    for n in 1..6 {
        jobs.send(n);
    }
    jobs.close();           // workers leave the loop once the queue is empty
    for t in workers {
        t.join();
    }
    results.close();
    var lines: [str] = [];
    while true {
        let Some(s) = results.recv() else { break };
        lines.push(s);
    }
    lines.sort();
    print(lines.len());     // 5
    print(lines[0]);        // 1 * 1 = 1
}
```

- A channel is a **handle**: its copies (for example the ones tasks capture) all refer to the same channel. The *values* that pass through it are copied, just like `spawn` captures, so the receiver shares nothing with the sender.
- `try_recv()` doesn't wait: if no value is ready it returns `None` at once.
- `send` on a closed channel, or a second `close`, panics.
- A task that returns no value has type `Task<void>`.

### Shared counters: Shared

When tasks need to change a common value, use `Shared<T>` (chapter 13). Every operation takes a lock, and `update` does the read-modify-write in one step, so the program below always prints 8000:

```alang
fn main() {
    let total = Shared::new(0);
    var tasks: [Task<void>] = [];
    for _g in 0..8 {
        tasks.push(spawn(fn() {
            for _i in 0..1000 {
                total.update(fn(n) => n + 1);
            }
        }));
    }
    for t in tasks {
        t.join();
    }
    print(total.get());    // 8000
}
```

Writing `total.set(total.get() + 1)` instead is wrong: two tasks can read the same value and write the same result. Since values are copied in and out this is a logic error, not a memory error, but still do everything that has to change together inside a single `update`.

### A parallel HTTP server

`HttpServer::serve_parallel` handles each connection in its own task, so a slow client doesn't hold up the others:

```text
import "std/http";

fn handle(r: HttpRequest) -> HttpResponse {
    return HttpResponse::text(200, "hello");
}

fn main() {
    let server = HttpServer::bind("0.0.0.0", 8080).unwrap();
    server.serve_parallel(handle);
}
```

> **In the interpreter** (`alang interp` and the playground) tasks run one after another on a single thread, when their results are needed (`join`, `detach`, or `recv` on an empty channel). Because tasks share no values the results are the same; only the order of output may differ. Tasks that wait for each other in turn (for example a server and its client in the same program) don't work in the interpreter. Use `alang run` or `alang build` for real concurrency.

---

## 23. Tests

Functions whose names start with `test_` and that take no parameters are tests. `alang test` runs each of them in its own process, so if one panics (for example because an `assert` fails) the others still run:

```alang
fn add(a: int, b: int) -> int {
    return a + b;
}

fn test_add() {
    assert(add(2, 2) == 4);
}

fn test_negative() {
    assert(add(-1, 1) == 0, "minus one plus one should be zero");
}

fn main() {
    print(add(1, 2));
}
```

```text
$ alang test add.al
add.al (2 test)
  ok          test_add (3 ms)
  ok          test_negative (2 ms)

sonuç: 2 başarılı, 0 başarısız
```

- Given a file, the tests in that file run. In a project without a file argument, the tests in the entry file and in every `.al` file in the `tests/` directory run.
- The output and panic message of a failing test are shown; if any test fails the command exits with code 1.
- Tests don't need a `main` function; files in `tests/` may `import` the project's files.

---

## 24. Where to go next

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
