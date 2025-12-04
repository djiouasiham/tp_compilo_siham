use std::str::FromStr;

// Helper functions for parsing constants
#[inline]
pub fn parse_hex_constant(s: &str) -> i32 {
    let trimmed = s.trim_end_matches(|c: char| c == 'u' || c == 'U' || c == 'l' || c == 'L');
    i32::from_str_radix(&trimmed[2..], 16).unwrap_or(0)
}

#[inline]
pub fn parse_oct_constant(s: &str) -> i32 {
    let trimmed = s.trim_end_matches(|c: char| c == 'u' || c == 'U' || c == 'l' || c == 'L');
    i32::from_str_radix(trimmed, 8).unwrap_or(0)
}

#[inline]
pub fn parse_dec_constant(s: &str) -> i32 {
    let trimmed = s.trim_end_matches(|c: char| c == 'u' || c == 'U' || c == 'l' || c == 'L');
    i32::from_str(trimmed).unwrap_or(0)
}

#[inline]
pub fn parse_char_constant(s: &str) -> i32 {
    // Remove quotes and handle escape sequences
    if s.len() < 3 {
        return 0;
    }
    let content = &s[1..s.len() - 1];

    if content.starts_with('\\') && content.len() >= 2 {
        match content.chars().nth(1).unwrap() {
            'n' => 10,  // newline
            't' => 9,   // tab
            'r' => 13,  // carriage return
            'b' => 8,   // backspace
            'f' => 12,  // form feed
            'a' => 7,   // bell
            'v' => 11,  // vertical tab
            '0' => 0,   // null
            '\\' => 92, // backslash
            '\'' => 39, // single quote
            c => c as i32,
        }
    } else {
        content.chars().next().unwrap_or('\0') as i32
    }
}

#[inline]
pub fn parse_string_literal(s: &str) -> String {
    // Remove quotes and handle escape sequences
    if s.len() < 2 {
        return String::new();
    }
    let content = &s[1..s.len() - 1];
    let mut result = String::new();
    let mut chars = content.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(&next) = chars.peek() {
                chars.next(); // consume the next character
                match next {
                    'n' => result.push('\n'),
                    't' => result.push('\t'),
                    'r' => result.push('\r'),
                    'b' => result.push('\x08'),
                    'f' => result.push('\x0c'),
                    'a' => result.push('\x07'),
                    'v' => result.push('\x0b'),
                    '0' => result.push('\0'),
                    '\\' => result.push('\\'),
                    '"' => result.push('"'),
                    c => result.push(c),
                }
            } else {
                result.push(c);
            }
        } else {
            result.push(c);
        }
    }
    result
}
