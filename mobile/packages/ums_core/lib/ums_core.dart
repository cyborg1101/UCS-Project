/// Money and time types for the UCS mobile app.
///
/// DR-M2 (SAD §10.5) forbids one feature importing another; it says nothing about
/// packages, which is why shared types live here rather than in a feature.
///
/// Money is a decimal string on the wire (SAD §6.5) and must never become a [double].
/// The mobile analysis options forbid `double` in money positions; this type keeps the
/// value as its string so the rule has something to protect.
library;

/// A monetary amount, held as its canonical decimal string.
final class Money {
  const Money._(this.raw);

  /// The wire form, e.g. `"10.50"`.
  final String raw;

  /// Parse a canonical decimal string with at most two fraction digits.
  ///
  /// Throws [FormatException] rather than coercing, so a caller cannot silently turn an
  /// `int` or `double` into money.
  factory Money.parse(String value) {
    if (!_pattern.hasMatch(value)) {
      throw FormatException('not a money string', value);
    }
    return Money._(value);
  }

  static final RegExp _pattern = RegExp(r'^-?\d{1,15}(\.\d{1,2})?$');

  @override
  bool operator ==(Object other) => other is Money && other.raw == raw;

  @override
  int get hashCode => raw.hashCode;

  @override
  String toString() => raw;
}

/// A UTC instant with microsecond precision, held as its ISO-8601 string.
final class Timestamp {
  const Timestamp._(this.raw);

  /// The wire form, e.g. `2026-12-06T09:15:42.123456Z`.
  final String raw;

  /// Parse a `Z`-terminated ISO-8601 instant with at most six fraction digits.
  factory Timestamp.parse(String value) {
    if (!_pattern.hasMatch(value)) {
      throw FormatException('not a UTC timestamp', value);
    }
    return Timestamp._(value);
  }

  static final RegExp _pattern =
      RegExp(r'^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d{1,6})?Z$');

  @override
  bool operator ==(Object other) => other is Timestamp && other.raw == raw;

  @override
  int get hashCode => raw.hashCode;

  @override
  String toString() => raw;
}
