#!/usr/bin/env python3
"""
Patches the client's UI component config (Source Flash/FlashSV1/ui/vietnam/xml/xml.png, a zip of
XML files that the client loads at startup) where it is older than the game code in 2.png.

  * coreI.xml, core.goodTip.MainPropertyItem / core.goodTip.armAngleItem: GoodTip (the item tooltip)
    expects a GhostStarContainer as the second fore item; without it every item tooltip throws
    "RangeError: Error #1125" and nothing is shown.
  * store.xml, HoleExpModel: holes 5 and 6 stop at level 4 in the client (maxLv/oprationLv 4), while the
    game server goes to level 5 with Mũi khoan cấp 5. Raise the client to 5, with the server's exp list
    (HoleLevelUpExpList in Server_Config).
  * choicefigure.xml, choicefigure.ButtonEnterGame.new / .old: the character creation screen showed one
    button, the .old one drawn with the "Tân Thủ" picture. Show both, each with its own picture: "Tân Thủ"
    (new player, as before) and "Người Chơi Cũ" (old player: skips the newbie quests that unlock fight items).

The loose copies next to xml.png get the same edit. Safe to run repeatedly.
Usage: deploy/patch-ui-config.py
"""
import os
import re
import shutil
import tempfile
import zipfile

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "Source Flash", "FlashSV1", "ui", "vietnam", "xml")
ARCHIVE = os.path.join(ROOT, "xml.png")

GHOST = "ddt.view.tips.GhostStarContainer"
# file -> list of (stylename, foreStyle it must have)
PATCHES = {
    "coreI.xml": [
        ("core.goodTip.MainPropertyItem", "core.GoodsTipTxt," + GHOST),
        ("core.goodTip.armAngleItem", None),  # keep its text style, append the container
    ],
}

# file -> list of (element, stylename, {attribute: value})
ATTRIBUTES = {
    "store.xml": [
        ("custom", "HoleExpModel", {"maxLv": "5", "oprationLv": "5", "explist": "400|600|700|800|1200"}),
        # "Đặt" (auto-place stones/charms) and "Liên tục": top right of the strength view, above the stone's "Mua",
        # the only free space; the view ends at x=325 (the bag list starts there). Orange pill like "Cường hóa".
        # TextButton sizes itself to its text plus backgoundInnerRectString (left, right, top, bottom padding).
        ("component", "store.StrengthAutoSetBtn", {"backStyle": "core.simplebtbg", "backgoundInnerRectString": "22,22,15,15,-1",
                                                   "x": "201", "y": "-8"}),
        ("component", "store.StrengthContinuousBtn", {"textStyle": "store.AutoOpenLabel", "fieldX": "17", "fieldY": "-2",
                                                      "x": "275", "y": "8"}),
    ],
    "quest.xml": [
        ("custom", "quest.rewardCellPos", {"y": "27"}),
    ],
    "choicefigure.xml": [
        ("component", "choicefigure.ButtonEnterGame.new",
         {"backStyle": "asset.choicefigure.btnEnterGame_new", "x": "252", "width": "213", "height": "73", "visible": "true"}),
        ("component", "choicefigure.ButtonEnterGame.old",
         {"backStyle": "asset.choicefigure.btnEnterGame_old", "x": "495", "width": "261", "height": "73", "visible": "true"}),
    ],
}

COMPONENTS = {
    "store.xml": [
        ("store.StrengthBtn",
         '<component classname="com.pickgliss.ui.controls.TextButton" stylename="store.StrengthAutoSetBtn" parentStyle="core.simplebt" backStyle="core.simplebtbg" backgoundInnerRectString="22,22,15,15,-1" x="201" y="-8"/>'),
        ("store.StrengthBtn",
         '<component classname="com.pickgliss.ui.controls.SelectedCheckButton" stylename="store.StrengthContinuousBtn" parentStyle="core.simpleSelectBtn" width="88" height="24" textStyle="store.AutoOpenLabel" fieldX="17" fieldY="-2" displacement="false" x="275" y="8"/>'),
        ("store.SellLeftAlerAutoSplitCk",
         '<component classname="com.pickgliss.ui.controls.TextButton" stylename="store.FusionEvenSplitButton" parentStyle="core.simplebt" x="201" y="207" width="88" height="24"/>'),
    ],
}


def patch_attributes(text, element_name, stylename, values):
    m = re.search(r'<' + element_name + r'\b[^>]*\bstylename="' + re.escape(stylename) + r'"[^>]*>', text)
    if not m:
        raise RuntimeError(f"{stylename} not found")
    element = m.group(0)
    for name, value in values.items():
        element, n = re.subn(r'(\s' + name + r'=")[^"]*(")', lambda a: a.group(1) + value + a.group(2), element)
        if n == 0:  # not there yet: add it before the end of the tag
            end = len(element) - (2 if element.endswith("/>") else 1)
            element = element[:end].rstrip() + f' {name}="{value}"' + element[end:]
        elif n != 1:
            raise RuntimeError(f"{stylename}: attribute {name} found {n} times")
    return text[:m.start()] + element + text[m.end():], element != m.group(0)


def patch_text(text, stylename, fore):
    pattern = re.compile(r'(<component\b[^>]*\bstylename="' + re.escape(stylename) + r'"[^>]*?\bforeStyle=")([^"]*)(")', re.S)
    m = pattern.search(text)
    if not m:
        raise RuntimeError(f"{stylename} not found")
    current = m.group(2)
    wanted = fore if fore else (current if GHOST in current else current + "," + GHOST)
    if current == wanted:
        return text, False
    return text[:m.start(2)] + wanted + text[m.end(2):], True


def patch_component_after(text, anchor_stylename, component):
    stylename = re.search(r'\bstylename="([^"]+)"', component).group(1)
    if f'stylename="{stylename}"' in text:
        return text, False
    anchor = re.search(r'<component\b(?=[^>]*\bstylename="' + re.escape(anchor_stylename) + r'")[^>]*>', text)
    if not anchor:
        raise RuntimeError(f"{anchor_stylename} not found")
    return text[:anchor.end()] + "\n" + component + text[anchor.end():], True


def patch_file_text(name, text):
    changed = False
    for stylename, fore in PATCHES.get(name, []):
        text, c = patch_text(text, stylename, fore)
        changed |= c
    for element_name, stylename, values in ATTRIBUTES.get(name, []):
        text, c = patch_attributes(text, element_name, stylename, values)
        changed |= c
    for anchor_stylename, component in COMPONENTS.get(name, []):
        text, c = patch_component_after(text, anchor_stylename, component)
        changed |= c
    return text, changed


FILES = list(PATCHES) + [name for name in ATTRIBUTES if name not in PATCHES]


def main():
    # 1. the zip the client actually loads
    with zipfile.ZipFile(ARCHIVE) as src:
        infos = src.infolist()
        data = {i.filename: src.read(i) for i in infos}
    changed_any = False
    for name in FILES:
        text, changed = patch_file_text(name, data[name].decode("utf-8"))
        if changed:
            data[name] = text.encode("utf-8")
            changed_any = True
    if changed_any:
        fd, tmp = tempfile.mkstemp(suffix=".zip", dir=ROOT)
        os.close(fd)
        with zipfile.ZipFile(tmp, "w") as dst:
            for i in infos:
                info = zipfile.ZipInfo(i.filename, date_time=i.date_time)
                info.compress_type = i.compress_type
                info.external_attr = i.external_attr
                dst.writestr(info, data[i.filename])
        shutil.copymode(ARCHIVE, tmp)  # mkstemp creates the file as 0600
        shutil.move(tmp, ARCHIVE)
    print(("patched " if changed_any else "ok      ") + os.path.relpath(ARCHIVE))

    # 2. loose copies, kept in sync for reference
    for name in FILES:
        path = os.path.join(ROOT, name)
        if not os.path.exists(path):
            continue
        with open(path, encoding="utf-8", newline="") as f:
            text = f.read()
        text, changed = patch_file_text(name, text)
        if changed:
            with open(path, "w", encoding="utf-8", newline="") as f:
                f.write(text)
        print(("patched " if changed else "ok      ") + os.path.relpath(path))


if __name__ == "__main__":
    main()
