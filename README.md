# Rust program to print ASCII table/values

## Install

With Cargo:

```
$ cargo install asciir
```

Or, without a Rust toolchain, download a prebuilt binary for Linux,
macOS, or Windows from the
[GitHub releases](https://github.com/kyclark/asciir/releases).

## Usage

```
$ asciir -h
Print ASCII table/values

Usage: asciir [VAL]...

Arguments:
  [VAL]...  Characters or codepoints (0-127) to convert [default: print the table]

Options:
  -h, --help     Print help
  -V, --version  Print version
```

Run with no arguments to print the ASCII table:

```
$ asciir
 33: !   52: 4   71: G   90: Z  109: m
 34: "   53: 5   72: H   91: [  110: n
 35: #   54: 6   73: I   92: \  111: o
 36: $   55: 7   74: J   93: ]  112: p
 37: %   56: 8   75: K   94: ^  113: q
 38: &   57: 9   76: L   95: _  114: r
 39: '   58: :   77: M   96: `  115: s
 40: (   59: ;   78: N   97: a  116: t
 41: )   60: <   79: O   98: b  117: u
 42: *   61: =   80: P   99: c  118: v
 43: +   62: >   81: Q  100: d  119: w
 44: ,   63: ?   82: R  101: e  120: x
 45: -   64: @   83: S  102: f  121: y
 46: .   65: A   84: T  103: g  122: z
 47: /   66: B   85: U  104: h  123: {
 48: 0   67: C   86: V  105: i  124: |
 49: 1   68: D   87: W  106: j  125: }
 50: 2   69: E   88: X  107: k  126: ~
 51: 3   70: F   89: Y  108: l  127: DEL
```

Run with one or more values to convert between codepoints and characters:

```
$ asciir 35 %
 35 = #
  % = 37
```

A single character, including a digit, is converted to its codepoint.
To give a codepoint below 10, use a leading zero:

```
$ asciir 5 05
  5 = 53
  5 = ENQ
```

Characters with no visible form, codepoints 0-32 and 127, are shown by their standard names, such as `NUL`, `HT` (tab), `LF` (newline), `SP` (space), and `DEL`:

```
$ asciir 09 32 127 " "
  9 = HT
 32 = SP
127 = DEL
 SP = 32
```

Values that are not a single ASCII character or a codepoint from 0 to 127 are reported on `STDERR`.
The other values are still converted, but the exit status is 1:

```
$ asciir Hey "" 😁 128
Input "Hey" must be a single character or a codepoint
Input "" must be a single character or a codepoint
"😁" is not an ASCII character
Codepoint 128 not in the range 0-127
```

## Author

Ken Youens-Clark <kyclark@gmail.com>
