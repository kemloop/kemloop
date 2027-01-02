import 'dart:typed_data';
import 'dart:ui' as ui;

/// The longest side of a photo that is sent, in pixels.
const maxPhotoSide = 2048;

/// A photo ready to send: only its pixels, in RGBA without transparency. What
/// the camera noted in the file, such as the place, is not here.
class PreparedPhoto {
  const PreparedPhoto(this.pixels, this.width, this.height);

  final Uint8List pixels;
  final int width;
  final int height;
}

/// Draws the photo in [bytes], turned as the camera says, at most
/// [maxPhotoSide] long. Throws if this device cannot open it.
Future<PreparedPhoto> preparePhoto(Uint8List bytes) async {
  final buffer = await ui.ImmutableBuffer.fromUint8List(bytes);
  final codec = await ui.instantiateImageCodecWithSize(buffer, getTargetSize: _fit);
  final original = (await codec.getNextFrame()).image;
  codec.dispose();
  final (width, height) = (original.width, original.height);
  final recorder = ui.PictureRecorder();
  ui.Canvas(recorder)
    ..drawColor(const ui.Color(0xFFFFFFFF), ui.BlendMode.src)
    ..drawImage(original, ui.Offset.zero, ui.Paint());
  final picture = recorder.endRecording();
  final flat = await picture.toImage(width, height);
  final data = await flat.toByteData();
  picture.dispose();
  original.dispose();
  flat.dispose();
  return PreparedPhoto(data!.buffer.asUint8List(), width, height);
}

ui.TargetImageSize _fit(int width, int height) {
  final side = width > height ? width : height;
  if (side <= maxPhotoSide) return ui.TargetImageSize(width: width, height: height);
  int scaled(int n) => (n * maxPhotoSide / side).round().clamp(1, maxPhotoSide);
  return ui.TargetImageSize(width: scaled(width), height: scaled(height));
}

/// What a file is, by its first bytes: its name can say anything.
enum FileLooks { photo, video, other }

FileLooks looksLike(Uint8List bytes) {
  bool at(int start, List<int> expected) {
    if (bytes.length < start + expected.length) return false;
    for (var i = 0; i < expected.length; i++) {
      if (bytes[start + i] != expected[i]) return false;
    }
    return true;
  }

  bool text(int start, String expected) => at(start, expected.codeUnits);

  if (text(4, 'ftyp')) {
    const still = ['heic', 'heix', 'heim', 'heis', 'hevc', 'mif1', 'msf1', 'avif', 'avis', 'crx '];
    return still.any((brand) => text(8, brand)) ? FileLooks.photo : FileLooks.video;
  }
  if (at(0, [0x1a, 0x45, 0xdf, 0xa3]) || (text(0, 'RIFF') && text(8, 'AVI '))) {
    return FileLooks.video;
  }
  final photo =
      at(0, [0xff, 0xd8, 0xff]) ||
      at(0, [0x89, 0x50, 0x4e, 0x47]) ||
      text(0, 'GIF8') ||
      (text(0, 'RIFF') && text(8, 'WEBP')) ||
      (text(0, 'BM') && at(6, [0, 0, 0, 0])) ||
      // TIFF, and the raw photos of most cameras.
      at(0, [0x49, 0x49, 0x2a, 0]) ||
      at(0, [0x4d, 0x4d, 0, 0x2a]);
  return photo ? FileLooks.photo : FileLooks.other;
}
