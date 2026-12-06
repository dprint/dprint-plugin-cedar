use std::path::Path;

use cedar_policy_formatter::Config;
use cedar_policy_formatter::policies_str_to_pretty;
use dprint_core::configuration::resolve_new_line_kind;

use crate::configuration::Configuration;

/// Error that occurred while formatting Cedar text.
#[derive(Debug, thiserror::Error)]
pub enum FormatError {
  /// The text could not be parsed or formatted by cedar-policy-formatter.
  #[error("{0}")]
  Cedar(String),
}

pub fn format_text(_file_path: &Path, input_text: &str, config: &Configuration) -> Result<Option<String>, FormatError> {
  let formatted = policies_str_to_pretty(input_text, &build_config(config))
    .map_err(|err| FormatError::Cedar(build_error_message(&err, input_text)))?;

  // cedar-policy-formatter always outputs \n
  if resolve_new_line_kind(input_text, config.new_line_kind) == "\n" {
    return Ok(if formatted == input_text { None } else { Some(formatted) });
  }

  // compare before converting the newlines so that unchanged text isn't copied
  let lines = split_at_newlines_outside_strings(&formatted);
  if input_text.split("\r\n").eq(lines) {
    Ok(None)
  } else {
    Ok(Some(to_crlf_outside_strings(&formatted)))
  }
}

fn build_config(config: &Configuration) -> Config {
  Config {
    line_width: config.line_width as usize,
    indent_width: config.indent_width as isize,
  }
}

/// Converts the newlines to CRLF, except the ones inside string literals.
fn to_crlf_outside_strings(text: &str) -> String {
  let mut lines = split_at_newlines_outside_strings(text);
  let mut result = String::with_capacity(text.len() + text.len() / 16);
  result.push_str(lines.next().unwrap_or_default());
  for line in lines {
    result.push_str("\r\n");
    result.push_str(line);
  }
  result
}

/// Splits the text at the newlines that aren't inside string literals.
///
/// A newline in a string is part of its value, and Cedar doesn't allow a
/// carriage return in a string, so converting it would change the string and
/// make the output fail to parse.
fn split_at_newlines_outside_strings(text: &str) -> impl Iterator<Item = &str> {
  let bytes = text.as_bytes();
  let mut line_start = 0;
  let mut index = 0;
  let mut in_string = false;
  let mut in_comment = false;
  let mut done = false;
  std::iter::from_fn(move || {
    if done {
      return None;
    }
    while let Some(&byte) = bytes.get(index) {
      index += 1;
      match byte {
        b'\n' if !in_string => {
          in_comment = false;
          let line = &text[line_start..index - 1];
          line_start = index;
          return Some(line);
        }
        b'"' if !in_comment => in_string = !in_string,
        // keep an escaped character, such as \", as it is
        b'\\' if in_string => index += 1,
        b'/' if !in_string && !in_comment && bytes.get(index) == Some(&b'/') => in_comment = true,
        _ => {}
      }
    }
    done = true;
    Some(&text[line_start..])
  })
}

/// Builds a message with the whole error chain and the location of each label,
/// since the error's `Display` implementation only shows the outermost message.
fn build_error_message(err: &miette::Report, text: &str) -> String {
  let mut message = format!("{err:#}");
  for label in err.labels().into_iter().flatten() {
    let (line, column) = line_and_column(text, label.offset());
    message.push_str(&format!("\n  at line {line}, column {column}"));
    if let Some(label_text) = label.label() {
      message.push_str(": ");
      message.push_str(label_text);
    }
  }
  message
}

/// Gets the one-based line and column of a byte offset in the text.
fn line_and_column(text: &str, offset: usize) -> (usize, usize) {
  let mut offset = offset.min(text.len());
  while !text.is_char_boundary(offset) {
    offset -= 1;
  }
  let text_before = &text[..offset];
  let line_start = text_before.rfind('\n').map(|index| index + 1).unwrap_or(0);
  let line = text_before.matches('\n').count() + 1;
  let column = text_before[line_start..].chars().count() + 1;
  (line, column)
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn gets_line_and_column() {
    let text = "a\nbc\n\u{e9}d";
    assert_eq!(line_and_column(text, 0), (1, 1));
    assert_eq!(line_and_column(text, 3), (2, 2));
    assert_eq!(line_and_column(text, 5), (3, 1));
    // the middle of a multi-byte character and past the end
    assert_eq!(line_and_column(text, 6), (3, 1));
    assert_eq!(line_and_column(text, 100), (3, 3));
  }
}
