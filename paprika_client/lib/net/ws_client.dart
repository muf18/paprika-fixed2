import 'dart:async';
import 'dart:typed_data';
import 'package:web_socket_channel/web_socket_channel.dart';
import '../proto/stream.pb.dart' as pb;

class StreamClient {
  final Uri uri;
  WebSocketChannel? _ch;
  final _updates = StreamController<pb.PriceUpdate>.broadcast();
  Stream<pb.PriceUpdate> get updates => _updates.stream;

  StreamClient(this.uri);

  void connect() {
    _ch = WebSocketChannel.connect(uri);
    _ch!.stream.listen((event) {
      if (event is Uint8List) {
        try {
          final msg = pb.PriceUpdate.fromBuffer(event);
          _updates.add(msg);
        } catch (_) {
          // ignore non-PriceUpdate frames
        }
      }
    });
  }

  void subscribe({required List<String> symbols, required List<String> timeframes}) {
    final s = pb.Subscribe()
      ..symbols.addAll(symbols)
      ..timeframes.addAll(timeframes)
      ..includeCandles = false;
    final bytes = s.writeToBuffer();
    _ch?.sink.add(bytes);
  }
}