import 'package:flutter/material.dart';

import 'package:dart_mtp_rs/dart_mtp_rs.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await RustLib.init();
  runApp(const MtpExampleApp());
}

class MtpExampleApp extends StatelessWidget {
  const MtpExampleApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        colorSchemeSeed: const Color(0xFF0F766E),
        useMaterial3: true,
      ),
      home: const MtpHomePage(),
    );
  }
}

class MtpHomePage extends StatefulWidget {
  const MtpHomePage({super.key});

  @override
  State<MtpHomePage> createState() => _MtpHomePageState();
}

class _MtpHomePageState extends State<MtpHomePage> {
  late Future<List<DeviceSummary>> _devicesFuture;

  @override
  void initState() {
    super.initState();
    _devicesFuture = _loadDevices();
  }

  Future<List<DeviceSummary>> _loadDevices() async {
    return listDevices();
  }

  void _refresh() {
    setState(() {
      _devicesFuture = _loadDevices();
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: const Text('dart_mtp_rs'),
        actions: [
          IconButton(
            onPressed: _refresh,
            icon: const Icon(Icons.refresh),
            tooltip: 'Refresh',
          ),
        ],
      ),
      body: FutureBuilder<List<DeviceSummary>>(
        future: _devicesFuture,
        builder: (context, snapshot) {
          if (snapshot.connectionState != ConnectionState.done) {
            return const Center(child: CircularProgressIndicator());
          }

          if (snapshot.hasError) {
            return Center(
              child: Padding(
                padding: const EdgeInsets.all(24),
                child: Text(
                  'Failed to list MTP devices:\n${snapshot.error}',
                  textAlign: TextAlign.center,
                ),
              ),
            );
          }

          final devices = snapshot.data ?? const <DeviceSummary>[];
          if (devices.isEmpty) {
            return const Center(
              child: Padding(
                padding: EdgeInsets.all(24),
                child: Text(
                  'No MTP devices found.\n\n'
                  'On Linux this can connect directly to the device, without gvfs or an MTP daemon.',
                  textAlign: TextAlign.center,
                ),
              ),
            );
          }

          return ListView.separated(
            padding: const EdgeInsets.all(16),
            itemCount: devices.length,
            separatorBuilder: (_, _) => const SizedBox(height: 12),
            itemBuilder: (context, index) {
              final device = devices[index];
              return Card(
                child: ListTile(
                  title: Text(
                    device.product ?? device.manufacturer ?? 'Unknown device',
                  ),
                  subtitle: Text(
                    [
                      if (device.manufacturer != null) device.manufacturer!,
                      if (device.serialNumber != null) 'Serial: ${device.serialNumber}',
                      'Location: ${device.locationId}',
                      if (device.speedMbps != null) 'Speed: ${device.speedMbps} Mbps',
                      'Reason: ${device.matchReason}',
                    ].join('\n'),
                  ),
                ),
              );
            },
          );
        },
      ),
    );
  }
}
