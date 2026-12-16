/// The UCS mobile start page. Structure only: no feature, no data, no socket.
library;

import 'package:ums_api/ums_api.dart';
import 'package:ums_core/ums_core.dart';

/// What the start page renders. Kept as data so the widget layer stays trivial and the
/// analyser has real types to check.
final class StartPageModel {
  /// Creates the start page model.
  const StartPageModel({
    required this.title,
    required this.subtitle,
    required this.surface,
  });

  /// The Arabic title shown to the user.
  final String title;

  /// One line of body text.
  final String subtitle;

  /// The endpoint family the app would talk to; M6 never issues a request.
  final EndpointFamily surface;
}

/// Build the start page model. Demonstrates the two shared packages compile together.
StartPageModel buildStartPage() {
  final zero = Money.parse('0.00');
  return StartPageModel(
    title: 'UCS',
    subtitle: 'المبلغ الافتراضي $zero',
    surface: EndpointFamily.bff,
  );
}
