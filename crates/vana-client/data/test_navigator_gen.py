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
