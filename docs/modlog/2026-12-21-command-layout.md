## Legacy command layout (2026-12-21)

- Read the command rows at the /say anchor used by parse_rows in client/textcmd.rs. In the 2,869,840-byte
  2019 installation the /heal, /yes, /no and /wave IDs were 0x30, 0x9f, 0x9e and 0xa0. In the 2,896,464-byte
  installation reporting 30251101_2 they were 0x32, 0xa9, 0xa8 and 0xaa.
- Compared the latter to the dispatch constants in client/textcmd.rs and the emote numbering in FUN_1007fcc0.
  The old IDs reach other handlers in the present client. The default English macro texts contain the intended
  command names. Support for other commands on the old layout remains open.
- The compatibility rule requires all four old mappings. It changes dispatch only. The help rows and flags
  remain as read from the installation. This was checked with the command table tests. Live behavior remains open.
