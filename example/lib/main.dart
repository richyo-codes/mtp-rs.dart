import 'dart:io';
import 'dart:typed_data';

import 'package:dart_mtp_rs/dart_mtp_rs.dart';
import 'package:material_ui/material_ui.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await RustLib.init();
  if (Platform.environment["DART_MTP_RS_SMOKE"] == "1") {
    // Exercise the bundled library without probing a real USB device.
    try {
      deviceInfo(handle: BigInt.zero);
    } on String catch (error) {
      if (error == "unknown device handle 0") exit(0);
      rethrow;
    }
    exit(1);
  }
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
      home: const MtpBrowserPage(),
    );
  }
}

class MtpBrowserPage extends StatefulWidget {
  const MtpBrowserPage({super.key});

  @override
  State<MtpBrowserPage> createState() => _MtpBrowserPageState();
}

class _MtpBrowserPageState extends State<MtpBrowserPage> {
  List<DeviceSummary> _devices = const [];
  List<StorageInfoDto> _storages = const [];
  List<ObjectInfoDto> _objects = const [];
  DeviceSummary? _selectedDevice;
  BigInt? _deviceHandle;
  StorageInfoDto? _selectedStorage;
  BigInt? _parentHandle;
  ObjectInfoDto? _selectedObject;
  bool _loading = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _refreshDevices();
  }

  Future<void> _refreshDevices() async {
    await _run(() async {
      final devices = await Future<List<DeviceSummary>>.sync(listDevices);
      if (!mounted) return;
      setState(() {
        _devices = devices;
        if (_selectedDevice != null &&
            !devices.any(
              (device) => device.locationId == _selectedDevice!.locationId,
            )) {
          _selectedDevice = null;
        }
      });
    });
  }

  Future<void> _connect(DeviceSummary device) async {
    await _run(() async {
      if (_deviceHandle != null) {
        await Future<void>.sync(() => closeDevice(handle: _deviceHandle!));
      }
      final handle = await Future<BigInt>.sync(
        () => openDeviceByLocation(locationId: device.locationId),
      );
      final storages = await Future<List<StorageInfoDto>>.sync(
        () => listStorages(handle: handle),
      );
      if (!mounted) return;
      setState(() {
        _selectedDevice = device;
        _deviceHandle = handle;
        _storages = storages;
        _selectedStorage = null;
        _objects = const [];
        _selectedObject = null;
        _parentHandle = null;
      });
    });
  }

  Future<void> _selectStorage(StorageInfoDto storage) async {
    setState(() {
      _selectedStorage = storage;
      _parentHandle = null;
      _selectedObject = null;
    });
    await _loadObjects();
  }

  Future<void> _loadObjects() async {
    final handle = _deviceHandle;
    final storage = _selectedStorage;
    if (handle == null || storage == null) return;
    await _run(() async {
      final objects = await Future<List<ObjectInfoDto>>.sync(
        () => listObjects(
          handle: handle,
          storageId: storage.id,
          parentHandle: _parentHandle,
        ),
      );
      if (!mounted) return;
      setState(() {
        _objects = objects;
        _selectedObject = null;
      });
    });
  }

  Future<void> _openFolder(ObjectInfoDto object) async {
    if (!object.isFolder) return;
    setState(() => _parentHandle = object.handle);
    await _loadObjects();
  }

  Future<void> _goUp() async {
    if (_parentHandle == null) return;
    setState(() => _parentHandle = null);
    await _loadObjects();
  }

  Future<void> _upload() async {
    final handle = _deviceHandle;
    final storage = _selectedStorage;
    if (handle == null || storage == null) return;
    final path = await _textDialog('Upload file', 'Local file path');
    if (path == null || path.isEmpty) return;
    await _run(() async {
      final file = File(path);
      final data = await file.readAsBytes();
      final filename = path.split(Platform.pathSeparator).last;
      await Future<BigInt>.sync(
        () => uploadObject(
          handle: handle,
          storageId: storage.id,
          parentHandle: _parentHandle,
          filename: filename,
          data: data,
        ),
      );
      await _loadObjects();
    });
  }

  Future<void> _download() async {
    final object = _selectedObject;
    final handle = _deviceHandle;
    final storage = _selectedStorage;
    if (object == null ||
        object.isFolder ||
        handle == null ||
        storage == null) {
      return;
    }
    final path = await _textDialog(
      'Download file',
      'Local destination path',
      initial: object.filename,
    );
    if (path == null || path.isEmpty) return;
    await _run(() async {
      final data = await Future<Uint8List>.sync(
        () => downloadObject(
          handle: handle,
          storageId: storage.id,
          objectHandle: object.handle,
        ),
      );
      await File(path).writeAsBytes(data);
      _showMessage('Downloaded ${object.filename}');
    });
  }

  Future<void> _createFolder() async {
    final handle = _deviceHandle;
    final storage = _selectedStorage;
    if (handle == null || storage == null) return;
    final name = await _textDialog('Create folder', 'Folder name');
    if (name == null || name.isEmpty) return;
    await _run(() async {
      await Future<BigInt>.sync(
        () => createFolder(
          handle: handle,
          storageId: storage.id,
          parentHandle: _parentHandle,
          name: name,
        ),
      );
      await _loadObjects();
    });
  }

  Future<void> _rename() async {
    final object = _selectedObject;
    final handle = _deviceHandle;
    final storage = _selectedStorage;
    if (object == null || handle == null || storage == null) return;
    final name = await _textDialog(
      'Rename object',
      'New name',
      initial: object.filename,
    );
    if (name == null || name.isEmpty) return;
    await _run(() async {
      await Future<void>.sync(
        () => renameObject(
          handle: handle,
          storageId: storage.id,
          objectHandle: object.handle,
          newName: name,
        ),
      );
      await _loadObjects();
    });
  }

  Future<void> _delete() async {
    final object = _selectedObject;
    final handle = _deviceHandle;
    final storage = _selectedStorage;
    if (object == null || handle == null || storage == null) return;
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Delete object?'),
        content: Text(object.filename),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, true),
            child: const Text('Delete'),
          ),
        ],
      ),
    );
    if (confirmed != true) return;
    await _run(() async {
      await Future<void>.sync(
        () => deleteObject(
          handle: handle,
          storageId: storage.id,
          objectHandle: object.handle,
        ),
      );
      await _loadObjects();
    });
  }

  Future<void> _copyOrMove({required bool move}) async {
    final object = _selectedObject;
    final handle = _deviceHandle;
    final storage = _selectedStorage;
    if (object == null || handle == null || storage == null) return;
    await _run(() async {
      if (move) {
        await Future<void>.sync(
          () => moveObject(
            handle: handle,
            storageId: storage.id,
            objectHandle: object.handle,
            newParentHandle: _parentHandle ?? BigInt.zero,
          ),
        );
      } else {
        await Future<BigInt>.sync(
          () => copyObject(
            handle: handle,
            storageId: storage.id,
            objectHandle: object.handle,
            newParentHandle: _parentHandle ?? BigInt.zero,
          ),
        );
      }
      await _loadObjects();
    });
  }

  Future<String?> _textDialog(
    String title,
    String label, {
    String? initial,
  }) async {
    final controller = TextEditingController(text: initial);
    return showDialog<String>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(title),
        content: TextField(
          controller: controller,
          autofocus: true,
          decoration: InputDecoration(labelText: label),
          onSubmitted: (value) => Navigator.pop(context, value),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, controller.text),
            child: const Text('OK'),
          ),
        ],
      ),
    );
  }

  Future<void> _run(Future<void> Function() action) async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      await action();
    } catch (error) {
      if (mounted) setState(() => _error = '$error');
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  void _showMessage(String message) {
    if (!mounted) return;
    ScaffoldMessenger.of(
      context,
    ).showSnackBar(SnackBar(content: Text(message)));
  }

  @override
  Widget build(BuildContext context) {
    final connected = _deviceHandle != null;
    return Scaffold(
      appBar: AppBar(
        title: const Text('MTP transfer browser'),
        actions: [
          if (_loading)
            const Padding(
              padding: EdgeInsets.all(16),
              child: SizedBox(
                width: 20,
                height: 20,
                child: CircularProgressIndicator(strokeWidth: 2),
              ),
            ),
          IconButton(
            onPressed: _refreshDevices,
            icon: const Icon(Icons.refresh),
            tooltip: 'Refresh devices',
          ),
        ],
      ),
      body: Column(
        children: [
          if (_error != null)
            MaterialBanner(
              content: Text(_error!),
              leading: const Icon(Icons.error_outline),
              actions: [
                TextButton(
                  onPressed: () => setState(() => _error = null),
                  child: const Text('Dismiss'),
                ),
              ],
            ),
          Expanded(
            child: Row(
              children: [
                SizedBox(width: 300, child: _buildDevices()),
                const VerticalDivider(width: 1),
                Expanded(
                  child: connected ? _buildBrowser() : _buildEmptyState(),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildDevices() {
    return ListView(
      padding: const EdgeInsets.all(12),
      children: [
        const ListTile(
          title: Text('Devices'),
          subtitle: Text('Direct USB MTP connection'),
        ),
        for (final device in _devices)
          Card(
            color: device.locationId == _selectedDevice?.locationId
                ? Theme.of(context).colorScheme.secondaryContainer
                : null,
            child: ListTile(
              leading: const Icon(Icons.phone_android),
              title: Text(
                device.product ?? device.manufacturer ?? 'MTP device',
              ),
              subtitle: Text(device.serialNumber ?? 'No serial number'),
              onTap: () => _connect(device),
            ),
          ),
        if (_devices.isEmpty)
          const Padding(
            padding: EdgeInsets.all(16),
            child: Text('No MTP devices found. Connect a device and refresh.'),
          ),
      ],
    );
  }

  Widget _buildEmptyState() {
    return const Center(
      child: Text('Select an MTP device to browse its files.'),
    );
  }

  Widget _buildBrowser() {
    return Column(
      children: [
        _buildStorageBar(),
        _buildToolbar(),
        Expanded(child: _buildObjects()),
      ],
    );
  }

  Widget _buildStorageBar() {
    return SizedBox(
      height: 78,
      child: ListView(
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.fromLTRB(12, 12, 12, 8),
        children: [
          for (final storage in _storages)
            Padding(
              padding: const EdgeInsets.only(right: 8),
              child: ChoiceChip(
                label: Text(
                  '${storage.description} (${_formatBytes(storage.freeSpace)} free)',
                ),
                selected: storage.id == _selectedStorage?.id,
                onSelected: (_) => _selectStorage(storage),
              ),
            ),
        ],
      ),
    );
  }

  Widget _buildToolbar() {
    final hasStorage = _selectedStorage != null;
    final hasObject = _selectedObject != null;
    return Wrap(
      spacing: 4,
      children: [
        IconButton(
          onPressed: hasStorage ? _goUp : null,
          icon: const Icon(Icons.arrow_upward),
          tooltip: 'Parent folder',
        ),
        IconButton(
          onPressed: hasStorage ? _loadObjects : null,
          icon: const Icon(Icons.refresh),
          tooltip: 'Refresh folder',
        ),
        IconButton(
          onPressed: hasStorage ? _upload : null,
          icon: const Icon(Icons.file_upload),
          tooltip: 'Upload local file',
        ),
        IconButton(
          onPressed: hasStorage ? _createFolder : null,
          icon: const Icon(Icons.create_new_folder),
          tooltip: 'Create folder',
        ),
        IconButton(
          onPressed: hasObject ? _download : null,
          icon: const Icon(Icons.file_download),
          tooltip: 'Download selected file',
        ),
        IconButton(
          onPressed: hasObject ? _rename : null,
          icon: const Icon(Icons.drive_file_rename_outline),
          tooltip: 'Rename',
        ),
        IconButton(
          onPressed: hasObject ? () => _copyOrMove(move: false) : null,
          icon: const Icon(Icons.content_copy),
          tooltip: 'Copy here',
        ),
        IconButton(
          onPressed: hasObject ? () => _copyOrMove(move: true) : null,
          icon: const Icon(Icons.drive_file_move),
          tooltip: 'Move here',
        ),
        IconButton(
          onPressed: hasObject ? _delete : null,
          icon: const Icon(Icons.delete_outline),
          tooltip: 'Delete',
        ),
      ],
    );
  }

  Widget _buildObjects() {
    if (_selectedStorage == null) {
      return const Center(child: Text('Select a storage.'));
    }
    if (_objects.isEmpty) {
      return const Center(child: Text('This folder is empty.'));
    }
    return ListView.separated(
      padding: const EdgeInsets.all(12),
      itemCount: _objects.length,
      separatorBuilder: (_, _) => const Divider(height: 1),
      itemBuilder: (context, index) {
        final object = _objects[index];
        return GestureDetector(
          behavior: HitTestBehavior.opaque,
          onDoubleTap: object.isFolder ? () => _openFolder(object) : null,
          child: ListTile(
            selected: object.handle == _selectedObject?.handle,
            leading: Icon(
              object.isFolder ? Icons.folder : Icons.insert_drive_file,
            ),
            title: Text(object.filename),
            subtitle: Text(
              object.isFolder ? 'Folder' : _formatBytes(object.size),
            ),
            onTap: () => setState(() => _selectedObject = object),
          ),
        );
      },
    );
  }

  String _formatBytes(BigInt value) {
    final bytes = value.toDouble();
    if (bytes < 1024) return '$value B';
    if (bytes < 1024 * 1024) return '${(bytes / 1024).toStringAsFixed(1)} KB';
    if (bytes < 1024 * 1024 * 1024) {
      return '${(bytes / (1024 * 1024)).toStringAsFixed(1)} MB';
    }
    return '${(bytes / (1024 * 1024 * 1024)).toStringAsFixed(1)} GB';
  }
}
