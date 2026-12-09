use anyhow::{bail, Result};
use clap::Parser;
use std::{
    io::{self, Write},
    process::ExitCode,
};
use transpose::transpose;

#[derive(Debug, Parser)]
#[command(version, about)]
/// Print ASCII table/values
pub struct Args {
    /// Characters or codepoints (0-127) to convert [default: print the table]
    #[arg(value_name = "VAL")]
    values: Vec<String>,
}

/// The standard names of the characters with no visible form: the control
/// characters 0-31, then space (32); DEL (127) is handled in `name`.
const NAMES: [&str; 33] = [
    "NUL", "SOH", "STX", "ETX", "EOT", "ENQ", "ACK", "BEL", "BS", "HT", "LF",
    "VT", "FF", "CR", "SO", "SI", "DLE", "DC1", "DC2", "DC3", "DC4", "NAK",
    "SYN", "ETB", "CAN", "EM", "SUB", "ESC", "FS", "GS", "RS", "US", "SP",
];

// --------------------------------------------------
/// Prints the table or the conversions and returns the exit code: failure
/// if any value could not be converted.
pub fn run(args: Args) -> ExitCode {
    match print(&args.values, &mut io::stdout().lock()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        // The reader went away (e.g., `asciir ... | head`): stop quietly.
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

// --------------------------------------------------
/// Returns whether every value was converted. Errors go to STDERR, and the
/// remaining values are still converted.
fn print(values: &[String], out: &mut impl Write) -> io::Result<bool> {
    if values.is_empty() {
        writeln!(out, "{}", ascii_table().join("\n"))?;
        return Ok(true);
    }

    let mut all_ok = true;
    for val in values {
        match convert(val) {
            Ok(line) => writeln!(out, "{line}")?,
            Err(e) => {
                // Keep STDOUT and STDERR in order.
                out.flush()?;
                eprintln!("{e}");
                all_ok = false;
            }
        }
    }
    Ok(all_ok)
}

// --------------------------------------------------
/// Converts a character to its codepoint or a codepoint to its character.
/// A single character, including a digit, is a character; a codepoint
/// below 10 can be given with a leading zero (e.g., "09").
fn convert(val: &str) -> Result<String> {
    let mut chars = val.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => {
            if c.is_ascii() {
                let code = c as u8;
                Ok(format!("{:>3} = {code}", name(code)))
            } else {
                bail!(r#""{val}" is not an ASCII character"#)
            }
        }
        _ if !val.is_empty() && val.bytes().all(|b| b.is_ascii_digit()) => {
            match val.parse::<u8>() {
                Ok(code) if code <= 127 => {
                    Ok(format!("{code:>3} = {}", name(code)))
                }
                _ => bail!("Codepoint {val} not in the range 0-127"),
            }
        }
        _ => {
            bail!(r#"Input "{val}" must be a single character or a codepoint"#)
        }
    }
}

// --------------------------------------------------
/// How a codepoint is shown: the character, or its name if it has no
/// visible form
fn name(code: u8) -> String {
    match code {
        0..=32 => NAMES[code as usize].to_string(),
        127 => "DEL".to_string(),
        _ => (code as char).to_string(),
    }
}

// --------------------------------------------------
fn ascii_table() -> Vec<String> {
    let range: Vec<u32> = (33..=127).collect();
    let mut nums = vec![0; 95];
    transpose(&range, &mut nums, 19, 5);
    let vals: Vec<String> = nums
        .iter()
        .map(|&i| format!("{i:3}: {}", name(i as u8)))
        .collect();

    vals.chunks(5).map(|v| v.join("  ")).collect()
}

// --------------------------------------------------
#[cfg(test)]
mod tests {
    use super::{ascii_table, convert, name};
    use pretty_assertions::assert_eq;

    #[test]
    fn test_convert() {
        let ok = |val: &str| convert(val).unwrap();
        let err = |val: &str| convert(val).unwrap_err().to_string();

        // Characters, including digits and invisible ones
        assert_eq!(ok("!"), "  ! = 33");
        assert_eq!(ok("~"), "  ~ = 126");
        assert_eq!(ok("5"), "  5 = 53");
        assert_eq!(ok("0"), "  0 = 48");
        assert_eq!(ok(" "), " SP = 32");
        assert_eq!(ok("\t"), " HT = 9");
        assert_eq!(ok("\x7f"), "DEL = 127");

        // Codepoints, two or more digits
        assert_eq!(ok("33"), " 33 = !");
        assert_eq!(ok("126"), "126 = ~");
        assert_eq!(ok("32"), " 32 = SP");
        assert_eq!(ok("127"), "127 = DEL");
        assert_eq!(ok("00"), "  0 = NUL");
        assert_eq!(ok("09"), "  9 = HT");
        assert_eq!(ok("010"), " 10 = LF");

        // Errors
        assert_eq!(err("128"), "Codepoint 128 not in the range 0-127");
        assert_eq!(err("256"), "Codepoint 256 not in the range 0-127");
        assert_eq!(
            err("99999999999999999999"),
            "Codepoint 99999999999999999999 not in the range 0-127"
        );
        assert_eq!(err("😁"), r#""😁" is not an ASCII character"#);
        assert_eq!(err("é"), r#""é" is not an ASCII character"#);
        assert_eq!(
            err(""),
            r#"Input "" must be a single character or a codepoint"#
        );
        assert_eq!(
            err("Hey"),
            r#"Input "Hey" must be a single character or a codepoint"#
        );
        assert_eq!(
            err("+5"),
            r#"Input "+5" must be a single character or a codepoint"#
        );
        assert_eq!(
            err("-1"),
            r#"Input "-1" must be a single character or a codepoint"#
        );
    }

    #[test]
    fn test_name() {
        assert_eq!(name(0), "NUL");
        assert_eq!(name(9), "HT");
        assert_eq!(name(31), "US");
        assert_eq!(name(32), "SP");
        assert_eq!(name(33), "!");
        assert_eq!(name(126), "~");
        assert_eq!(name(127), "DEL");
        // Every codepoint has a name
        for code in 0..=127 {
            assert!(!name(code).is_empty());
        }
    }

    #[test]
    fn test_ascii_table() {
        let table = vec![
            r##" 33: !   52: 4   71: G   90: Z  109: m"##,
            r##" 34: "   53: 5   72: H   91: [  110: n"##,
            r##" 35: #   54: 6   73: I   92: \  111: o"##,
            r##" 36: $   55: 7   74: J   93: ]  112: p"##,
            r##" 37: %   56: 8   75: K   94: ^  113: q"##,
            r##" 38: &   57: 9   76: L   95: _  114: r"##,
            r##" 39: '   58: :   77: M   96: `  115: s"##,
            r##" 40: (   59: ;   78: N   97: a  116: t"##,
            r##" 41: )   60: <   79: O   98: b  117: u"##,
            r##" 42: *   61: =   80: P   99: c  118: v"##,
            r##" 43: +   62: >   81: Q  100: d  119: w"##,
            r##" 44: ,   63: ?   82: R  101: e  120: x"##,
            r##" 45: -   64: @   83: S  102: f  121: y"##,
            r##" 46: .   65: A   84: T  103: g  122: z"##,
            r##" 47: /   66: B   85: U  104: h  123: {"##,
            r##" 48: 0   67: C   86: V  105: i  124: |"##,
            r##" 49: 1   68: D   87: W  106: j  125: }"##,
            r##" 50: 2   69: E   88: X  107: k  126: ~"##,
            r##" 51: 3   70: F   89: Y  108: l  127: DEL"##,
        ];
        assert_eq!(ascii_table(), table);
    }
}
