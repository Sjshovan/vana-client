import unittest

from navigator_gen import Catalogue


class CatalogueTest(unittest.TestCase):
    def test_unique_contact_only_when_both_sources_agree(self):
        game = {"zones": {"100": "Place"}, "actors": {"100": {"17186817": "Sage"}},
                "entries": {"q:0:7": [7, "News", "Client: Sage (Hall, Place)"]}}
        data = Catalogue(game, {"version": 1, "places": {}, "guides": {}})
        for status, name in [("cutscene_only", "Sage"), ("normal", "Impostor")]:
            data.actor(17186817, "PLACE", "Sage", name, [1, 2, 3], status)
        self.assertEqual(data.finish()["guides"]["q:0:7"], [["Place", "Journal zone"]])
        data.actor(17186817, "PLACE", "Sage", "Sage", [1, 2, 3], "normal")
        result = data.finish()
        self.assertEqual(result["guides"]["q:0:7"], [["Sage", "Journal client"]])
        self.assertEqual(result["places"]["Sage"]["zone"], 100)

    def test_campaign_contacts_and_coordinates_without_facing(self):
        import tempfile
        from pathlib import Path
        game = {"entries": {"m:7:1": [1, "Smokescreen I (S)", ""],
                            "m:7:2": [2, "Smokescreen I (W)", ""]},
                "actors": {"80": {"17104897": "Rasdinice"}}, "zones": {"80": "Southern San d'Oria [S]"}}
        data = Catalogue(game, {"version": 1, "places": {}, "guides": {}})
        with tempfile.TemporaryDirectory() as base:
            directory = Path(base) / "data/zones/City"
            directory.mkdir(parents=True)
            (directory / "npcs.yaml").write_text(
                "npcs:\n  17104897:\n    display_name: Rasdinice\n    at: [4, -3, 6]\n    status: normal\n")
            data.load_places(Path(base))
        self.assertEqual(data.finish()["guides"], {"m:7:1": [["Rasdinice", "Campaign officer"]]})

    def test_job_quest_matches_unique_title_and_preserves_returns(self):
        data = Catalogue({"entries": {"q:2:31": [31, "+The Fanged One", ""]},
                          "zones": {"241": "Windurst Woods", "120": "Sauromugue Champaign"}},
                         {"version": 1, "places": {}, "guides": {}})
        actor = ("Perih Vashai", 241, (1, 2, 3))
        data.by_name["perihvashai"].append(actor)
        data.quest_targets("1.Ranger Quest - The Fanged One", """
            onmob_target = "Perih Vashai",
            route_to = "Sauromugue Champaign",
            onmob_target = {"unverified", "bones"},
            onmob_target = "Perih Vashai",
        """, {"Perih Vashai": actor, "bones": ("Bones", 120, (5, 2, 4))}, {})
        self.assertEqual(data.finish()["guides"]["q:2:31"], [
            ["Perih Vashai", "Guide stop"], ["Bones", "Guide option"], ["Perih Vashai", "Guide stop"]])

    def test_ambiguous_quest_and_unknown_script_not_assigned(self):
        data = Catalogue({"entries": {"q:2:1": [1, "Same", ""], "q:3:1": [1, "Same", ""]}, "zones": {}},
                         {"version": 1, "places": {}, "guides": {}})
        for name in ["Same", "Other"]:
            data.quest_targets(name, 'onmob_target = "Trader"', {"Trader": ("Trader", 10, (1, 2, 3))}, {})
        self.assertEqual(data.finish()["guides"], {})

    def test_walkthrough_requires_log_and_title_and_does_not_copy_text(self):
        import tempfile
        from pathlib import Path
        game = {"entries": {"m:11:10": [202, "__Claidie's Concern", ""]},
                "zones": {"5": "Attohwa Chasm", "233": "Chateau d'Oraguille"}}
        data = Catalogue(game, {"version": 1, "places": {}, "guides": {}})
        data.by_name["halver"].append(("Halver", 233, (10, 0, 2)))
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "pages/missions/tvr/202.lua"
            path.parent.mkdir(parents=True)
            page = ("    title = 'Claidie\\'s Concern',\n"
                    "    source = 'https://www.bg-wiki.com/ffxi/The_Voracious_Resurgence_Mission_3-2',\n"
                    "        ['Starting NPC'] = '{p:Halver}, {z:Chateau d\\'Oraguille}',\n"
                    "    body = [=[\n* Some instructions {z:Attohwa Chasm}\n]=]")
            path.write_text(page.replace("Concern", "Unknown"))
            data.load_chronicle(Path(tmp))
            self.assertNotIn("m:11:10", data.finish()["guides"])
            path.write_text(page)
            data.load_chronicle(Path(tmp))
        result = data.finish()
        self.assertNotIn("Some instructions", str(result))
        self.assertEqual(result["guides"]["m:11:10"],
                         [["Halver", "Starting NPC"], ["Attohwa Chasm", "Wiki zone"]])
        self.assertEqual(result["pages"]["m:11:10"], "The_Voracious_Resurgence_Mission_3-2")

    def test_branch_links_go_to_the_matching_subsection_only(self):
        import tempfile
        from pathlib import Path
        game = {"entries": {"m:4:43": [560, "____Where Messengers Gather", ""],
                            "m:4:45": [564, "______Head Wind", ""]},
                "zones": {"5": "Attohwa Chasm", "233": "Chateau d'Oraguille"}}
        data = Catalogue(game, {"version": 1, "places": {}, "guides": {}})
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "pages/missions/cop/560.lua"
            path.parent.mkdir(parents=True)
            path.write_text("    title = 'Where Messengers Gather',\n"
                            "    source = 'https://www.bg-wiki.com/ffxi/Promathia_Mission_5-3/Ulmia\\'s_Path',\n"
                            "    body = [=[\n=4 Head Wind\n* Go to {p:Attohwa Chasm}\n"
                            "=4 Other\n* Return to {z:Chateau d\\'Oraguille}\n]=]")
            data.load_chronicle(Path(tmp))
        result = data.finish()
        self.assertEqual(result["guides"]["m:4:45"], [["Attohwa Chasm", "Wiki zone"]])
        self.assertEqual(result["pages"]["m:4:45"], "Promathia_Mission_5-3/Ulmia's_Path")

    def test_mog_house_quest_has_guidance_without_a_world_pin(self):
        data = Catalogue({"entries": {"q:4:102": [102, "Moogles in the Wild", ""]}, "zones": {}},
                         {"version": 1, "places": {}, "guides": {}})
        out = data.finish()
        self.assertIn("Mog House", out["notes"]["q:4:102"])
        self.assertFalse(out["guides"])

    def test_zone_in_the_journal_is_a_reference_without_a_fake_pin(self):
        game = {"entries": {"m:1:0": [0, "News", "Visit Port Bastok."]},
                "zones": {"236": "Port Bastok", "235": "Bastok Markets"}}
        data = Catalogue(game, {"version": 1, "places": {}, "guides": {}})
        out = data.finish()
        self.assertEqual(out["places"]["Port Bastok"], {"zone": 236})
        self.assertEqual(out["guides"]["m:1:0"], [["Port Bastok", "Journal zone"]])

    def test_conflicting_or_unknown_references_never_replace_curated_steps(self):
        data = Catalogue({"entries": {}, "actors": {}, "zones": {}},
                         {"version": 1, "places": {}, "guides": {"q:0:1": [["Original", "First"]]}})
        self.assertEqual(data.finish()["guides"]["q:0:1"], [["Original", "First"]])


if __name__ == "__main__":
    unittest.main()
