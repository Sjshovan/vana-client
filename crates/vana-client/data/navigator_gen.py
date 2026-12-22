"""Build a private Navigator guide from the installed journal and a local LandSandBoat checkout.

Input is JSON over stdin from generate_local_guide. Only the coordinates and labels that
match the installed name tables are kept. Never execute scripts from the server tree.
"""
from collections import Counter, defaultdict
from pathlib import Path
import json
import os
import math
import re
import sys

QUEST = "sandoria bastok windurst jeuno otherareas outlands ahturhgan crystalwar abyssea adoulin coalition".split()
MISSION = "sandoria bastok windurst zilart cop assault toau campaign wotg soa rov tvr acp amk asa".split()


def compact(s):
    return "".join(c.lower() for c in s if c.isalnum())


def clean(name):
    return bool(name and compact(name) and len(name.encode()) <= 80 and name.isprintable()
                and not name.startswith(("NPC[", "DIRECTOR", "???", "DOOR_")))


def records(path):
    # Only the literal, top-level data entries used by QuestHelper. No Lua execution.
    text = re.sub(r"--[^\n]*", "", path.read_text(encoding="utf-8-sig"))
    chunks = re.split(r'^    \["([^"]+)"\]\s*=\s*\{', text, flags=re.M)
    return zip(chunks[1::2], chunks[2::2])


class Catalogue:
    def __init__(self, game, starter):
        self.game = game
        self.starter = starter
        self.by_name = defaultdict(list)
        self.by_script = defaultdict(list)
        self.contacts = defaultdict(dict)
        self.log = defaultdict(list)
        self.stops = defaultdict(list)
        for key, (number, title, _) in game["entries"].items():
            kind, area, _ = key.split(":")
            if compact(title):
                self.log[kind, int(area), compact(title)].append(key)

    def actor(self, ident, folder, script, name, pos, status):
        zone = (ident - 0x1000000) >> 12
        if (status != "normal" or not clean(name) or len(pos) != 3 or not any(pos)
                or not all(math.isfinite(n) and abs(n) < 32768 for n in pos)
                or str(zone) not in self.game["zones"]):
            return
        stock = self.game["actors"].get(str(zone), {}).get(str(ident))
        if not stock or compact(name) != compact(stock):
            return
        record = (name, zone, tuple(pos))
        self.by_name[compact(name)].append(record)
        self.by_script[folder.upper(), script].append(record)

    def load_places(self, root):
        # Only the top-level NPC record fields are relevant. Ignore nested render settings.
        for path in sorted((root / "data/zones").glob("*/npcs.yaml")):
            text = path.read_text(encoding="utf-8")
            chunks = re.split(r"(?m)^  (\d+):\s*$", text)
            for ident, block in zip(chunks[1::2], chunks[2::2]):
                fields = {key: value.strip().strip("'\"").replace("''", "'")
                          for key, value in re.findall(r"(?m)^    (\w+):[ \t]+(.+)$", block)}
                pos = fields.get("at", "").strip("[]").split(",")
                if len(pos) != 4 or not all(re.fullmatch(r"-?\d+(?:\.\d+)?", v.strip()) for v in pos[:3]):
                    continue
                self.actor(int(ident), path.parent.name, fields.get("script"), fields.get("display_name"),
                           list(map(float, pos[:3])), fields.get("status"))

    def match(self, kind, area, title):
        matches = self.log.get((kind, area, compact(title)), [])
        return matches[0] if len(matches) == 1 else None

    def load_scripts(self, root):
        for kind, folder, groups in [("q", "quests", QUEST), ("m", "missions", MISSION)]:
            for path in sorted((root / "scripts" / folder).glob("*/*.lua")):
                script = path.read_text(encoding="utf-8-sig", errors="replace")
                ref = re.search(r"(?:Quest|Mission):new\(\s*xi\.[\w.]+,\s*xi\.(?:quest|mission)\.id\.(\w+)\.(\w+)", script)
                if not ref or ref[1].lower() not in groups:
                    continue
                area = groups.index(ref[1].lower())
                key = self.match(kind, area, ref[2])
                if not key or key in self.starter["guides"]:
                    continue
                # A scripted actor may be optional. Keep that distinction even for a single match.
                blocks = re.split(r"(?m)^\s*\[xi\.zone\.(\w+)\]\s*=", script)
                for zone, block in zip(blocks[1::2], blocks[2::2]):
                    for name in re.findall(r"""(?m)^\s*\[['"]([^'"]+)['"]\]\s*=""", block):
                        records = self.by_script.get((zone, name), [])
                        if len(records) == 1:
                            self.contacts[key][records[0]] = "Related contact"

    def client(self, description):
        match = re.search(r"(?i)\bclient\s*:\s*([^\n(]+)", description)
        if not match:
            return None
        contacts = self.by_name.get(compact(match[1]), [])
        if len(contacts) == 1:
            return contacts[0]
        explicit = [n for n in contacts if self.game["zones"][str(n[1])] in description]
        return explicit[0] if len(explicit) == 1 else None

    def load_missions(self, base):
        # Match titles within a mission log. Never infer an ID from the rank or a filename.
        areas = dict(SanDoria=0, Bastok=1, Windurst=2, Zilart=3, ChainsOfPromathia=4)
        zones = dict(re.findall(r'^\s*\["([^"]+)"\]\s*=\s*(\d+)', (base / "zones.lua").read_text(encoding="utf8"), re.M))
        targets = {}
        for name, section in records(base / "locations.lua"):
            point = re.search(r'target_pos\s*=\s*\{([^}]+)\}', section)
            region = re.search(r'\bzone\s*=\s*"([^"]+)"', section)
            if not region or not point:
                continue
            zone = zones.get(region[1])
            if zone not in self.game["zones"]:
                continue
            coords = dict(re.findall(r'([xyz])\s*=\s*(-?\d+(?:\.\d+)?)', point[1]))
            if len(coords) != 3:
                continue
            pos = tuple(float(coords[k]) for k in "xyz")
            if not any(pos) or max(map(abs, pos)) > 4096:
                continue
            npc = re.search(r'trigger_npc\s*=\s*"([^"]+)"', section)
            title = npc[1] if npc else name
            matches = [p for p in self.by_name.get(compact(title), []) if p[1] == int(zone)
                       and math.dist(p[2], pos) <= 12]
            if len(matches) == 1:
                targets[name] = matches[0]
            elif not npc and clean(name):
                targets[name] = (name.replace("-", " ").title(), int(zone), pos)
        for file, area in areas.items():
            for title, section in records(base / "Missions" / (file + ".lua")):
                title = title.split(": ", 1)[-1]
                key = self.match("m", area, title)
                if not key or key in self.starter["guides"]:
                    continue
                for text in re.findall(r'\bonmob_target\s*=\s*(\{[^{}]*\}|"[^"]+")', section):
                    group = re.findall(r'"([^"]+)"', text)
                    for name in group:
                        if name in targets:
                            self.stops[key].append((targets[name], "Guide option" if len(group) > 1 else "Guide stop"))

    def mentioned_zones(self):
        # A zone name in an entry is a search hint. It may be the starting point.
        zones = defaultdict(list)
        for zone, label in self.game["zones"].items():
            if clean(label) and len(label) >= 5:
                zones[label].append(int(zone))
        labels = [n for n in zones if len(zones[n]) == 1]
        if not labels:
            return
        pattern = re.compile(r"(?<!\w)(?:" + "|".join(map(re.escape, sorted(labels, key=len, reverse=True))) + r")(?!\w)")
        for key, (_, title, desc) in self.game["entries"].items():
            if clean(title):
                for name in dict.fromkeys(pattern.findall(" ".join(desc.split()))):
                    yield key, name, zones[name][0]

    def finish(self):
        out = {"version": 1, "places": dict(self.starter["places"]), "guides": dict(self.starter["guides"])}
        labels = {}
        for records in self.by_name.values():
            for name, zone, pos in records:
                if sum(1 for r in records if r[1] == zone) != 1:
                    continue
                label = name if len(records) == 1 else f"{name} ({zone})"
                if not clean(label):
                    continue
                point = dict(zone=zone, pos=list(pos), npc=True)
                if label in out["places"] and out["places"][label] != point:
                    continue
                out["places"][label] = point
                labels[(name, zone, pos)] = label
        for key, (_, title, desc) in self.game["entries"].items():
            if key in out["guides"] or not clean(title):
                continue
            client = self.client(desc) if key.startswith("q:") else None
            contacts = self.contacts[key].copy()
            if client:
                contacts[client] = "Journal client"
            rows = []
            for place, role in self.stops[key]:
                name, zone, pos = place
                label = labels.get(place, name)
                if not clean(label):
                    continue
                if label not in out["places"]:
                    out["places"][label] = dict(zone=zone, pos=list(pos))
                existing = out["places"][label]
                if existing["zone"] == zone and existing.get("pos") == list(pos):
                    rows.append([label, role])
                    contacts.pop(place, None)
            rows.extend([labels[p], hint] for p, hint in contacts.items() if p in labels)
            if rows:
                out["guides"][key] = rows
        for key, label, zone in self.mentioned_zones():
            if key in self.starter["guides"] or (label in out["places"] and "pos" in out["places"][label]):
                continue
            rows = out["guides"].setdefault(key, [])
            if any(out["places"][place]["zone"] == zone for place, _ in rows):
                continue
            out["places"][label] = dict(zone=zone)
            rows.append([label, "Journal zone"])
        return out


def main():
    root = Path(sys.argv[1])
    source = Path(__file__).with_name("navigator.json")
    game = json.load(sys.stdin.buffer)
    data = Catalogue(game, json.loads(source.read_text(encoding="utf8")))
    data.load_places(root)
    data.load_scripts(root)
    if "VANA_QUESTHELPER" in os.environ:
        data.load_missions(Path(os.environ["VANA_QUESTHELPER"]) / "data")
    out = data.finish()
    stats = Counter(key.split(":")[0] for key in out["guides"])
    roles = Counter(row[1] for guide in out["guides"].values() for row in guide)
    print(stats, roles.most_common(7), len(out["places"]), file=sys.stderr)
    print(json.dumps(out, separators=(",", ":")))


if __name__ == "__main__":
    main()
