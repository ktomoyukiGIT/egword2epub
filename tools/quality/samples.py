"""検査用の EPUB を、コマンド版（egword2epub-rs）で作る。原稿はすべて自作の架空のもの。"""
import json
from pathlib import Path
import struct
import zlib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
# 出力の名前：（原稿、画像フォルダ、設定、横書きか）。画像フォルダの None は、その場で作る画像
SAMPLES = {
    'neko-vertical': (ROOT / 'sample/neko-done.txt', ROOT / 'sample', ROOT / 'sample/neko.toml', False),
    'neko-horizontal': (ROOT / 'sample/neko-done.txt', ROOT / 'sample', ROOT / 'sample/neko.toml', True),
    'structure-vertical': (HERE / 'fixtures/structure.txt', None, HERE / 'fixtures/structure.toml', False),
    'structure-horizontal': (HERE / 'fixtures/structure.txt', None, HERE / 'fixtures/structure.toml', True),
    'notes-vertical': (HERE / 'fixtures/notes.txt', None, None, False),
    'notes-horizontal': (HERE / 'fixtures/notes.txt', None, None, True),
    'plain': (HERE / 'fixtures/plain.txt', None, None, False),
}


def png(width, height):
    """単色の、正しい PNG"""
    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
    row = b'\0' + b'\xb0' * width
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 0, 0, 0, 0))
            + chunk(b'IDAT', zlib.compress(row * height)) + chunk(b'IEND', b''))


# 1×1 の、正しい GIF
GIF = (b'GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff,\x00\x00\x00\x00'
       b'\x01\x00\x01\x00\x00\x02\x02D\x01\x00;')


def write_images(folder):
    folder.mkdir()
    for name, size in (('cover', (1200, 1600)), ('opener', (600, 800)), ('figure', (320, 240)), ('mark', (32, 32))):
        (folder / (name + '.png')).write_bytes(png(*size))
    (folder / 'plain.gif').write_bytes(GIF)


def generate(run, offline, timeout, run_process):
    """run/samples に EPUB を作り、場所の一覧を返す。作れない・思わぬ警告が出たときは止める"""
    destination = run / 'samples'
    destination.mkdir()
    build = ['cargo', 'build', '--locked', '-p', 'egword2epub-rs', '--message-format=json-render-diagnostics']
    result = run_process(build + (['--offline'] if offline else []), run / 'build.log', timeout)
    if result.get('returncode') != 0:
        raise RuntimeError('コマンド版を作れない: ' + json.dumps(result, ensure_ascii=False))
    program = None
    for line in (run / 'build.log').read_text(encoding='utf-8').splitlines():
        if line.startswith('{'):
            program = json.loads(line).get('executable') or program
    if not program:
        raise RuntimeError('コマンド版の場所がわからない')
    images = destination / 'images'
    write_images(images)
    books = []
    for name, (text, folder, config, horizontal) in SAMPLES.items():
        conf = destination / (name + '.toml')
        conf.write_text(('writing_mode = "horizontal"\n' if horizontal else '')
                        + (config.read_text(encoding='utf-8') if config else ''), encoding='utf-8')
        book = destination / (name + '.epub')
        log = run / (name + '.log')
        result = run_process([program, str(text), str(folder or images), str(book), '--config', str(conf)], log, timeout)
        output = log.read_text(encoding='utf-8')
        # plain は章のない本なので、その警告だけを見込む
        expected = 1 if name == 'plain' else 0
        warned = output.count('\n  ')
        if result.get('returncode') != 0 or not book.is_file() or warned != expected:
            raise RuntimeError(f'{name} を作れないか、思わぬ警告が出た:\n{output}')
        books.append(book)
    return books
