/// The UCS mobile API surface.
///
/// DR-M3 (SAD §10.5): the allowed endpoints are `/bff` and `/sync` only, and the generated
/// client must contain nothing else. This file is the hand-written stand-in for the
/// CON-01/SP-08 output until the Dart generator is verified (it is NOT verified — see
/// docs/where_we_are/others/engineering_records/spikes/SP-08.md §4). It deliberately exposes nothing outside the two
/// families so the DR-M3 check has a real subject.
library;

/// The endpoint families the client may address.
enum EndpointFamily {
  /// The backend-for-frontend surface.
  bff('/bff'),

  /// The offline synchronisation surface.
  sync('/sync');

  const EndpointFamily(this.prefix);

  /// The URL prefix.
  final String prefix;
}

/// Build a request path inside one of the two allowed families.
///
/// Rejects a path that does not start with the family prefix, so a caller cannot smuggle
/// an arbitrary endpoint through this function.
String endpointPath(EndpointFamily family, String suffix) {
  final normalised = suffix.startsWith('/') ? suffix : '/$suffix';
  if (!normalised.startsWith(family.prefix)) {
    throw ArgumentError.value(
      suffix,
      'suffix',
      'must start with ${family.prefix} (DR-M3)',
    );
  }
  return normalised;
}
