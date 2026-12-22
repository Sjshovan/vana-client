package org.vanaclient;

/** Run on the host with java -ea. No Android device or account required. */
public final class DestinationIndexTest {
    public static void main(String[] args) {
        DestinationIndex index = new DestinationIndex();
        index.add("Missions", "m:2:0", "The Horutoto Ruins Experiment", "Visit Hakkuru-Rinkuru", "Port Windurst", true);
        index.add("Missions", "m:2:0", "The Horutoto Ruins Experiment", "Check the gate", "Inner Horutoto Ruins", true);
        index.add("NPCs", "", "Hakkuru-Rinkuru", "Nearby", "Port Windurst", true);
        index.add("Quests", "q:2:1", "Unknown", "No guide yet", "", false);
        assert index.results("Missions", "", "").size() == 1;
        assert index.results("Missions","", "hakkuru rinkuru").get(0).key.equals("m:2:0");
        assert index.results("Missions","m:2:0","").size() == 2;
        assert index.results("Missions","m:2:0","gate").get(0).id == -3;
        assert index.results("NPCs","","Hakkuru").get(0).id == -4;
        assert index.results("Players","","Hakkuru").isEmpty();
        assert !index.results("Quests","","").get(0).available;
        assert index.results("Missions","m:2:2","").isEmpty();
        index.add("Quests", "q:2:28", "Teacher's Pet", "Talk to Moreno-Toeno", "Windurst Waters", true);
        assert index.onlyStop("Quests", "q:2:28") == -6;
        assert index.onlyStop("Missions", "m:2:0") == -1;
        assert index.onlyStop("Quests", "q:2:1") == -1;
        assert index.onlyStop("NPCs", "") == -1;
        index.add("Quests","q:0:2","Errand","Related contact · Merchant","Bastok Mines",true);
        index.add("Missions","m:1:4","Survey","Journal zone · Port Bastok","Port Bastok",true);
        assert index.onlyStop("Quests","q:0:2") == -1;
        assert index.onlyStop("Missions","m:1:4") == -1;
        assert index.results("Missions","m:1:4","").get(0).available;
        assert index.needsSearch("Quests","q:2:1");
        assert !index.needsSearch("Quests","q:2:28");
        assert !index.needsSearch("Missions","m:1:4");
        assert !index.needsSearch("Quests","q:2:999");
    }
}
