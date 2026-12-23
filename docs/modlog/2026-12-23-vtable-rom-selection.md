## ROM selection across file tables (2026-12-23)

- In the saved CatsEyeXI main game and DAT overlays, table pairs 1 through 9 all map resource 132945
  to ROM byte 1 and FTABLE bytes E7 0D. The game contains `ROM/27/103.DAT`. Deriving the folder from
  the last table number instead produced `ROM9/27/103.DAT`, which is absent.
- Compared the old and new stock index paths for every mapped ID in four local snapshots. Reading the ROM
  byte and the packed offset from the same pair changed 2,520 of 90,432 CatsEyeXI IDs. All 35 distinct
  corrected files exist. The 1,438 other ROM10 paths absent from the saved file lists remain unresolved.
- Those 1,438 IDs appear in the server overlay tables and are absent from the base game tables in that
  installation. None are mapped in the other three snapshots. Four paths also exist in HorizonXI but
  correspond to different IDs. For example, `ROM10/1/24.DAT` maps to 113243 in the CatsEyeXI tables
  and 16624 in HorizonXI. A path match alone cannot establish that a file is interchangeable.
- No paths changed in the original installation (30261204_0, 86,124 IDs), HorizonXI (build 27, 86,191 IDs)
  or Eden (535, 79,491 IDs). Zero entries still leave earlier mappings intact. The last nonzero entry
  still wins, including the 72 HorizonXI ROM10 overrides.
- These checks establish local file availability. Retail lookup precedence remains inferred. Server login
  and in-game use of the changed IDs were not tested.
