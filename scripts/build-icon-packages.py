#!/usr/bin/env python3
"""构建内置默认图标和独立插件；--check 验证资源与源图一致。"""
import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ROLES = ('folder document presentation spreadsheet apk installer disk-image ebook design '
         'pdf archive json image video audio application code text generic').split()
BADGES = set('document presentation spreadsheet apk installer disk-image ebook design pdf archive'.split())
TINTS = {'#9fc0ff': .40, '#5c90ff': 0, '#79a8ff': .18, '#c7dcff': .68, '#d9e7ff': .80}

# 轻彩：统一纸张轮廓、低饱和底色、清楚的类别符号。所有图形为本项目原创。
COLORS = {
    'document': ('#4479bc', '#edf3fc'), 'presentation': ('#c87845', '#fff2e8'),
    'spreadsheet': ('#45876c', '#edf7f1'), 'apk': ('#6b8b47', '#f1f6e9'),
    'installer': ('#75839b', '#f0f3f8'), 'disk-image': ('#707e97', '#f0f3f8'),
    'ebook': ('#b38a44', '#fcf5e7'), 'design': ('#9a72ac', '#f7effa'),
    'pdf': ('#c06062', '#fff0f0'), 'archive': ('#ae874c', '#fcf4e8'),
    'json': ('#a48243', '#faf5e9'), 'image': ('#549984', '#edf8f4'),
    'video': ('#9476b9', '#f5f0fb'), 'audio': ('#b66b92', '#fbf0f6'),
    'application': ('#718ad0', '#f0f3fd'), 'code': ('#598ea2', '#eef6f9'),
    'text': ('#7c8c9c', '#f1f4f7'), 'generic': ('#8b96a6', '#f2f4f7'),
}
GLYPHS = {
    'document': '<path d="M23 24h15M23 30h11"/>',
    'presentation': '<rect x="22" y="23" width="19" height="10" rx="1"/><path d="M31.5 33v3M27 36h9"/>',
    'spreadsheet': '<rect x="22" y="23" width="19" height="12" rx="1"/><path d="M22 29h19M29 23v12"/>',
    'apk': '<path d="M24 32v-3a8 8 0 0 1 16 0v3zM26 21l-2-3M38 21l2-3"/><path d="M28 27h.1M36 27h.1"/>',
    'installer': '<path d="M32 22v11m-5-5 5 5 5-5M22 30v6h20v-6"/>',
    'disk-image': '<circle cx="32" cy="28" r="8"/><circle cx="32" cy="28" r="2"/>',
    'ebook': '<path d="M22 23h7q3 0 3 3 0-3 3-3h7v12h-7q-3 0-3 2-1-2-4-2h-6zM32 26v11"/>',
    'design': '<path d="M32 20l9 8-9 8-9-8zM32 20v8"/><circle cx="32" cy="28" r="2"/>',
    'pdf': '<path d="M25 33l6-12 7 12M28 29h7"/>',
    'archive': '<path d="M29 20h5m-5 5h5m-5 5h5"/><rect x="28" y="33" width="7" height="3" rx="1"/>',
    'json': '<path d="M27 26h-2q-3 0-3 3v4q0 3-3 3 3 0 3 3v4q0 3 3 3h2M37 26h2q3 0 3 3v4q0 3 3 3-3 0-3 3v4q0 3-3 3h-2"/>',
    'image': '<rect x="21" y="26" width="23" height="20" rx="3"/><path d="M22 43l7-7 5 5 4-4 5 5"/><circle cx="36.5" cy="32" r="2"/>',
    'video': '<rect x="20" y="27" width="24" height="20" rx="4"/><path d="M29 32l9 5-9 5z"/>',
    'audio': '<path d="M29 43V29l13-3v14M29 33l13-3"/><ellipse cx="25" cy="44" rx="4" ry="3"/><ellipse cx="38" cy="41" rx="4" ry="3"/>',
    'application': '<rect x="20" y="26" width="25" height="21" rx="3"/><path d="M20 32h25M25 29h.1M29 29h.1M26 38l-3 3 3 3M32 44h7"/>',
    'code': '<path d="M27 29l-7 7 7 7M37 29l7 7-7 7M34 26l-5 20"/>',
    'text': '<path d="M23 27h17M23 34h17M23 41h12"/>',
    'generic': '<path d="M24 28h15M24 35h15M24 42h9"/>',
}

# 岚彩：设计稿的彩色字签与紫色层叠目录；标签由宿主按实际扩展名绘制。
LAN_COLORS = {
    'document': '#3779bf', 'presentation': '#d66838', 'spreadsheet': '#238863',
    'apk': '#54864b', 'installer': '#63758d', 'disk-image': '#63758d',
    'ebook': '#a67831', 'design': '#9b62b6', 'pdf': '#cf4b44', 'archive': '#bc8136',
    'json': '#be832c', 'image': '#36888a', 'video': '#8a66c4', 'audio': '#c14f88',
    'application': '#6676c8', 'code': '#a25936', 'text': '#425975', 'generic': '#66788c',
}


def lan_icon(role):
    start = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">'
    if role == 'folder':
        return (start +
                '<path d="M12 22a8 8 0 0 1 8-8h11l6 5h11a8 8 0 0 1 8 8v8H12z" fill="#a67aff"/>'
                '<path d="M16 23v-1a4 4 0 0 1 4-4h9l5 5z" fill="#e3d4ff"/>'
                '<rect x="12" y="25" width="44" height="21" rx="7" fill="#d6c0ff"/>'
                '<rect x="12" y="29" width="44" height="21" rx="7" fill="#b994ff"/>'
                '</svg>')
    color = LAN_COLORS[role]
    return (start +
            '<rect x="3" y="12" width="58" height="44" rx="10" fill="#221351" fill-opacity="0.12"/>'
            f'<rect x="3" y="10" width="58" height="44" rx="10" fill="{color}"/>'
            '<rect x="3" y="10" width="58" height="44" rx="10" fill="#ffffff" fill-opacity="0.31"/>'
            f'<rect x="3" y="14" width="58" height="40" rx="9" fill="{color}"/>'
            '</svg>')


def lan_package():
    return {
        'schemaVersion': 1, 'id': 'aether.icons-lan-color', 'name': '岚彩', 'version': '1.0.0',
        'description': '紫色层叠文件夹、彩色圆角字签与居中扩展名，可独立搭配任意皮肤',
        'contributes': {'fileIcons': {
            'icons': {role: dict(svg=lan_icon(role), extensionBadge=role != 'folder',
                                 **({'badgePosition': 'center'} if role != 'folder' else {}))
                      for role in ROLES},
            'folderTints': {'#a67aff': 0, '#e3d4ff': .72, '#d6c0ff': .57, '#b994ff': .24},
        }},
    }


def soft_icon(role):
    if role == 'folder':
        return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">'
                '<path d="M7 19a5 5 0 0 1 5-5h13l6 6h21a5 5 0 0 1 5 5v23a5 5 0 0 1-5 5H12a5 5 0 0 1-5-5z" fill="#c8a25c"/>'
                '<path d="M7 27h50v21a5 5 0 0 1-5 5H12a5 5 0 0 1-5-5z" fill="#e6c781"/>'
                '<path d="M13 22h37" fill="none" stroke="#f5e7bd" stroke-width="3" stroke-linecap="round"/>'
                '<path d="M13 48h11" fill="none" stroke="#f5e7bd" stroke-width="2.5" stroke-linecap="round"/></svg>')
    color, paper = COLORS[role]
    badge = f'<rect x="11" y="39" width="43" height="15" rx="4" fill="{color}"/>' if role in BADGES else ''
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">'
            f'<path d="M17 7h21l12 12v33a5 5 0 0 1-5 5H17a5 5 0 0 1-5-5V12a5 5 0 0 1 5-5z" fill="{paper}" stroke="{color}" stroke-width="2" stroke-linejoin="round"/>'
            f'<path d="M38 8v11h11" fill="none" stroke="{color}" stroke-width="2" stroke-linejoin="round"/>'
            f'<g fill="none" stroke="{color}" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">{GLYPHS[role]}</g>{badge}</svg>')


def package(style):
    original = style == 'original'
    assets = ROOT / 'crates/aether-gpui/src/views/appearance/assets'
    return {
        'schemaVersion': 1, 'id': f'official.icons-{style}',
        'name': '原版' if original else '轻彩', 'version': '1.0.0',
        'description': '原有彩色文件与文件夹图标' if original else '柔和底色、简洁轮廓与彩色文件标识',
        'contributes': {'fileIcons': {
            'icons': {role: {'svg': (assets / f'{role}.svg').read_text() if original else soft_icon(role),
                             'extensionBadge': role in BADGES} for role in ROLES},
            'folderTints': TINTS if original else {'#c8a25c': 0, '#e6c781': .28, '#f5e7bd': .68},
        }},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    for style in ('original', 'soft-color', 'lan-color'):
        path = ROOT / ('crates/aether-core/src/icon_plugins/default.json'
                       if style == 'original' else f'plugins/icons/{style}.json')
        content = json.dumps(lan_package() if style == 'lan-color' else package(style),
                             ensure_ascii=False, indent=2) + '\n'
        if args.check:
            if not path.exists() or path.read_text() != content:
                raise SystemExit(f'Stale icon package: {path}')
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
        print(f'{style}: 19 icons; {len(content.encode())} bytes')


if __name__ == '__main__':
    main()
