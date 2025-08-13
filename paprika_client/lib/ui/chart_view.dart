import 'dart:async';
import 'package:flutter/material.dart';
import '../proto/stream.pb.dart' as pb;

class PriceChart extends StatefulWidget {
  final Stream<pb.PriceUpdate> stream;
  const PriceChart({super.key, required this.stream});

  @override
  State<PriceChart> createState() => _PriceChartState();
}

class _PriceChartState extends State<PriceChart> {
  final List<pb.PriceUpdate> _buf = [];
  StreamSubscription? sub;

  @override
  void initState() {
    super.initState();
    sub = widget.stream.listen((e) {
      setState(() { _buf.add(e); if (_buf.length > 1000) _buf.removeAt(0); });
    });
  }
  @override
  void dispose() { sub?.cancel(); super.dispose(); }

  @override
  Widget build(BuildContext context) {
    return ListView.builder(
      itemCount: _buf.length,
      itemBuilder: (_, i) {
        final e = _buf[i];
        return ListTile(
          dense: true,
          title: Text("${e.symbol} ${e.price}"),
          subtitle: Text("${e.venue} ${e.serverTime}"),
        );
      },
    );
  }
}