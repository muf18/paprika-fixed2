import 'package:flutter/material.dart';
import 'net/ws_client.dart';
import 'ui/chart_view.dart';
import 'proto/stream.pb.dart' as pb;

void main() => runApp(const PaprikaApp());

class PaprikaApp extends StatefulWidget {
  const PaprikaApp({super.key});
  @override
  State<PaprikaApp> createState() => _PaprikaAppState();
}

class _PaprikaAppState extends State<PaprikaApp> {
  late final StreamClient client;
  List<String> selected = const ["BTC/USD"];

  @override
  void initState() {
    super.initState();
    client = StreamClient(Uri.parse("ws://localhost:8080/ws"));
    client.connect();
    client.subscribe(symbols: selected, timeframes: const ["1m"]);
  }

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      home: Scaffold(
        appBar: AppBar(title: const Text('Paprika')),
        body: PriceChart(stream: client.updates),
      ),
    );
  }
}