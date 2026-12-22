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
        self.by_folder = {}
        self.script_zones = defaultdict(dict)
        self.pages = {}
        self.wiki_actors = defaultdict(dict)
        self.wiki_zones = defaultdict(dict)
        self.log = defaultdict(list)
        self.stops = defaultdict(list)
        self.route_zones = defaultdict(dict)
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
            ids = {(int(n) - 0x1000000) >> 12 for n in chunks[1::2]}
            if len(ids) == 1:
                zone = ids.pop()
                if str(zone) in self.game["zones"]:
                    self.by_folder[path.parent.name.upper()] = zone
            for ident, block in zip(chunks[1::2], chunks[2::2]):
                fields = {key: value.strip().strip("'\"").replace("''", "'")
                          for key, value in re.findall(r"(?m)^    (\w+):[ \t]+(.+)$", block)}
                pos = fields.get("at", "").strip("[]").split(",")
                if len(pos) not in (3, 4) or not all(re.fullmatch(r"-?\d+(?:\.\d+)?", v.strip()) for v in pos[:3]):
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
                if not key and kind == "m" and area == 10 and ref[2] in ("EDDIES_OF_DESPAIR_I", "EDDIES_OF_DESPAIR_II"):
                    number = 130 if ref[2].endswith("_I") else 232
                    entries = self.log.get(("m", 10, "eddiesofdespair"), [])
                    key = next((k for k in entries if self.game["entries"][k][0] == number), None)
                if not key or key in self.starter["guides"]:
                    continue
                # A scripted actor may be optional. Keep that distinction even for a single match.
                blocks = re.split(r"(?m)^\s*\[xi\.zone\.(\w+)\]\s*=", script)
                for zone, block in zip(blocks[1::2], blocks[2::2]):
                    if zone in self.by_folder:
                        ident = self.by_folder[zone]
                        self.script_zones[key][ident] = self.game["zones"][str(ident)]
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

    def quest_targets(self, title, section, targets, zones):
        # The filename is a zone or job, not a journal area. Require a single title across all areas.
        title = re.sub(r"^\d+\.[^:]+ Quest - |^Genkai \d+[a-z]?: ", "", title)
        simple = re.sub(r" - (Item Drop|Key Item)$| \([^)]+\)$", "", title)
        matches = [key for (kind, _, name), keys in self.log.items()
                   if kind == "q" and name == compact(simple) for key in keys]
        if len(matches) == 1:
            self.guide_targets(matches[0], section, targets, zones, title != simple)

    def guide_targets(self, key, section, targets, zones, variant=False):
        if not key or key in self.starter["guides"]:
            return
        for text in re.findall(r'\bonmob_target\s*=\s*(\{[^{}]*\}|"[^"]+")', section):
            group = re.findall(r'"([^"]+)"', text)
            for name in group:
                if name in targets:
                    role = "Guide option" if variant or len(group) > 1 else "Guide stop"
                    record = (targets[name], role)
                    if not variant or record not in self.stops[key]:
                        self.stops[key].append(record)
        for name in re.findall(r'\broute_to\s*=\s*"([^"]+)"', section):
            zone = zones.get(name)
            if zone in self.game["zones"]:
                self.route_zones[key][int(zone)] = self.game["zones"][zone]

    def load_walkthroughs(self, base):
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
                self.guide_targets(key, section, targets, zones)
        for folder in ["Quests", "Jobs", "Limit Breaks"]:
            for path in sorted((base / folder).glob("*.lua")):
                for title, section in records(path):
                    self.quest_targets(title, section, targets, zones)

    def load_chronicle(self, base):
        """Use page identity and named links only. Never execute Lua or copy the walkthrough."""
        books = dict(missions="sandoria bastok windurst zilart cop assault toau campaign wotg adoulin rov tvr acp mkd asa",
                     quests="sandoria bastok windurst jeuno other outlands toau wotg abyssea adoulin coalition")
        by_zone = defaultdict(list)
        for zone, label in self.game["zones"].items():
            by_zone[compact(label)].append(int(zone))
        for folder, books_list in books.items():
            kind = folder[0]
            for area, group in enumerate(books_list.split()):
                for path in sorted((base / "pages" / folder / group).glob("*.lua")):
                    text = path.read_text(encoding="utf8").replace("\\'", "'")
                    title = re.search(r"(?m)^    title = '(.+)',$", text)
                    link = re.search(r"(?m)^    source = 'https://www\.bg-wiki\.com/ffxi/([^\\?#\s]+)',$", text)
                    if not title or not link or len(link[1].encode()) > 240 or any(
                            part in ("", ".", "..") for part in link[1].split("/")):
                        continue
                    candidates = self.log.get((kind, area, compact(title[1])), [])
                    if not candidates:
                        candidates = self.log.get((kind, area, compact("The " + title[1])), [])
                    if len(candidates) > 1:
                        candidates = [k for k in candidates if str(self.game["entries"][k][0]) == path.stem]
                    if len(candidates) != 1:
                        continue
                    key = candidates[0]
                    self.pages[key] = link[1]
                    if key in self.starter["guides"]:
                        continue
                    body = text.partition("    body = ")[2]
                    section = None
                    for line in text.splitlines():
                        # CoP's branching objectives have their own DAT entry on a shared page.
                        if kind == "m" and area == 4 and line.startswith("="):
                            heading = re.sub(r"^=\d+ ", "", line).split(" (Windurst Path)")[0].split(" (San d'Oria Path)")[0]
                            section = self.match(kind, area, heading)
                            if section and section not in self.starter["guides"]:
                                self.pages[section] = link[1]
                            else:
                                section = None
                            continue
                        start = "['Starting NPC'] =" in line
                        if not start and (not line.startswith("* ") or line not in body):
                            continue
                        links = re.findall(r"\{([znp]):([^}|]+)(?:\|[^}]*)?\}", line)
                        zones = set()
                        for typ, label in links:
                            ids = by_zone.get(compact(label), [])
                            if typ in ("z", "p") and len(ids) == 1:
                                zone = ids[0]
                                zones.add(zone)
                                self.wiki_zones[key][zone] = self.game["zones"][str(zone)]
                                if section:
                                    self.wiki_zones[section][zone] = self.game["zones"][str(zone)]
                        for typ, label in links:
                            if typ != "n" and not (typ == "p" and start and zones):
                                continue
                            places = self.by_name.get(compact(label), [])
                            matching = [p for p in places if not zones or p[1] in zones]
                            if len(matching) == 1:
                                self.wiki_actors[key].setdefault(matching[0], "Starting NPC" if start else "Wiki NPC")
                                if section:
                                    self.wiki_actors[section].setdefault(matching[0], "Wiki NPC")

    def supplement(self):
        # References for entries whose scripts are missing or just stubs. Never attach
        # a coordinate without finding the same actor in both the DAT and its zone.
        # Sources and distinctions between leads and objectives are in docs/navigator.md.
        for key, (_, title, _) in self.game["entries"].items():
            if key.startswith("m:10:") and title.startswith("「ヴァナ・ディールの星唄」を始めるには"):
                for zone in (230, 235, 238):
                    if str(zone) in self.game["zones"]:
                        self.script_zones[key][zone] = self.game["zones"][str(zone)]
        for kind, area, title, actors, zones in [
            ("q", 4, "Records of Eminence", [("Rolandienne", 230), ("Isakoth", 235),
                ("Fhelm Jobeizat", 241), ("Eternal Flame", 256)], []),
            ("q", 4, "Unity Concord", [("Urbiolaine", 230), ("Igsli", 235),
                ("Teldro-Kesdrodo", 241), ("Nunaarl Bthtrogg", 256)], []),
            ("q", 5, "The Sahagin's Key", [("Gimb", 252)], [176]),
            ("q", 7, "Her Memories: Verdure Footfalls", [("Miah Riyuh", 94)], []),
            ("q", 7, "A Farewell to Felines", [("Voidwatch Officer", z) for z in (230, 235, 238)], []),
            ("q", 7, "Provenance", [], [222]),
            ("q", 7, "Crystal Guardian", [], [222]),
            ("q", 10, "Analyze: Yorcia Weald", [], [257]),
            ("m", 8, "Her Memories", [("Miah Riyuh", 94), ("Adelbrecht", 87), ("Mainchelite", 80)], []),
            ("m", 11, "The Cardians' Duty", [("Shantotto", 239)], [242]),
            ("m", 10, "Fate's Call", [], [230, 235, 238]),
            ("m", 10, "The Endless Sky", [], [230, 235, 238]),
            ("m", 10, "An Unending Song", [], [230, 235, 238]),
            ("m", 10, "Fall from Grace", [], [102, 108, 117]),
            ("m", 10, "Call of the Void", [], [102, 108, 117]),
            ("m", 10, "Pretender to the Throne", [], [289]),
            ("m", 10, "The River Runs Red", [], [291]),
            ("m", 10, "Good Things Come in Threes", [], [291]),
            ("m", 10, "Tackling the Problem", [], [293]),
            ("m", 10, "Absolute Trust", [], [293]),
            ("m", 10, "Death Cares Not", [], [290]),
            ("m", 10, "No Time Like the Future", [], [290]),
            ("m", 10, "Sin", [], [290]),
            ("m", 10, "Rhapsodies of Vana'diel", [], [230, 235, 238]),
            ("m", 3, "To Commence RotZ", [], [252]),
            ("m", 12, "Banishing the Echo", [], [184, 157, 158, 179]),
        ]:
            key = self.match(kind, area, title)
            if not key:
                continue
            for name, zone in actors:
                for actor in self.by_name.get(compact(name), []):
                    if actor[1] == zone:
                        self.contacts[key][actor] = "Related contact"
            for zone in zones:
                if str(zone) in self.game["zones"]:
                    self.script_zones[key][zone] = self.game["zones"][str(zone)]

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
            contacts = self.wiki_actors[key].copy()
            contacts.update(self.contacts[key])
            if key.startswith("m:7:"):
                # https://ffxi.gamerescape.com/wiki/Campaign_Ops
                officers = {"(S)": ("Rasdinice", 80), "(B)": ("Hieronymus", 87), "(W)": ("Emhi Tchaoryo", 94)}
                if title[-3:] in officers:
                    name, zone = officers[title[-3:]]
                    for actor in self.by_name.get(compact(name), []):
                        if actor[1] == zone:
                            contacts[actor] = "Campaign officer"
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
        def add_zone(key, label, zone, role):
            if key in self.starter["guides"] or not clean(label):
                return
            if label in out["places"] and out["places"][label] != dict(zone=zone):
                return
            rows = out["guides"].setdefault(key, [])
            if not any(out["places"][place]["zone"] == zone for place, _ in rows):
                out["places"][label] = dict(zone=zone)
                rows.append([label, role])

        for key, zones in self.route_zones.items():
            for zone, label in zones.items():
                add_zone(key, label, zone, "Guide zone")
        for key, label, zone in self.mentioned_zones():
            add_zone(key, label, zone, "Journal zone")
        for key, zones in self.script_zones.items():
            for zone, label in zones.items():
                add_zone(key, label, zone, "Related zone")
        for key, zones in self.wiki_zones.items():
            for zone, label in zones.items():
                add_zone(key, label, zone, "Wiki zone")
        # A chapter has no destination of its own. Offer the locations of the
        # first child that has a reference, keeping the relationship explicit.
        for area in (4, 9, 10, 11):
            keys = sorted((k for k in self.game["entries"] if k.startswith(f"m:{area}:")),
                          key=lambda k: int(k.rsplit(":", 1)[1]))
            for i, key in enumerate(keys[:-1]):
                title = self.game["entries"][key][1]
                branch = area == 4 and title in ("____Emerald Waters", "____Memories of a Maiden")
                if key in out["guides"] or (title.startswith("_") and not branch):
                    continue
                child = keys[i+1]
                if self.game["entries"][child][1].startswith("_") and child in out["guides"]:
                    out["guides"][key] = [[name, "Chapter opening"] for name, _ in out["guides"][child]]
                    if child in self.pages:
                        self.pages[key] = self.pages[child]
        # These log rows describe an event, a menu or a private room. A pin on
        # a public map would misdirect the player. Never borrow a nearby NPC.
        for kind, area, title, note in [
            ("m", 3, "The Outlands", "Story record · See The New Frontier and Welcome t'Norg"),
            ("m", 3, "The Last Verse", "Completion record · No further travel"),
            ("m", 4, "The Last Verse", "Completion record · No further travel"),
            ("m", 9, "fin", "Completion record · No further travel"),
            ("m", 10, "Penance", "Continue the previous cutscene"),
            ("m", 10, "Nary a Cloud in Sight", "Continue the previous cutscene"),
            ("m", 10, "A Rhapsody for the Ages", "Ending cutscene · No further travel"),
            ("m", 11, "Your Decision", "Continues from the previous cutscene"),
            ("m", 13, "A Moogle Kupo d'Etat", "Speak to the Moogle in your Mog House"),
            ("q", 4, "Give a Moogle a Break", "Mog House · Check your furnishings and speak to the Moogle"),
            ("q", 4, "Moogles in the Wild", "Mog House · Check your furnishings and speak to the Moogle"),
            ("q", 10, "Gather:", "No location in the title · Check the assignment in your journal"),
        ]:
            key = self.match(kind, area, title)
            if key and key not in out["guides"]:
                out.setdefault("notes", {})[key] = note
        if self.pages:
            out["pages"] = self.pages
        return out


def main():
    root = Path(sys.argv[1])
    source = Path(__file__).with_name("navigator.json")
    game = json.load(sys.stdin.buffer)
    data = Catalogue(game, json.loads(source.read_text(encoding="utf8")))
    data.load_places(root)
    data.load_scripts(root)
    if "VANA_QUESTHELPER" in os.environ:
        data.load_walkthroughs(Path(os.environ["VANA_QUESTHELPER"]) / "data")
    if "VANA_CHRONICLE" in os.environ:
        data.load_chronicle(Path(os.environ["VANA_CHRONICLE"]))
    data.supplement()
    out = data.finish()
    if "VANA_GUIDE_AUDIT" in os.environ:
        # Keep titles and the coverage report local, separate from the APK and guide.
        items = {k: [title, out["guides"].get(k, [])] for k, (_, title, _) in game["entries"].items()}
        with Path(os.environ["VANA_GUIDE_AUDIT"]).open("x", encoding="utf8") as f:
            json.dump(items, f, ensure_ascii=False, indent=1)
    stats = Counter(key.split(":")[0] for key in out["guides"])
    roles = Counter(row[1] for guide in out["guides"].values() for row in guide)
    print(stats, roles.most_common(7), len(out["places"]), file=sys.stderr)
    print(json.dumps(out, separators=(",", ":")))


if __name__ == "__main__":
    main()
