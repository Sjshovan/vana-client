## Older English text resources (2026-12-21)

- In 30251101_2 the /say, /heal, /yes and /wave help entries are in English file 55687 at slot 0x23.
  The current 0x24 lookup selected 55690, which contains none of those command strings. Use the base slot
  through the layout-aware lookup. Reproduced and checked with english_command_help_names_the_actual_commands.
- File 55693 at slot 0x21 contains the Trust line for message 711. Slot 0x22 returned file 55676 and an
  empty line after the speaker's name. The trust_party_line test passed after using the base slot.
- File 55672 contains 0xc00-byte objective records. Record 0xe001 has the same id, text fields at 0x20
  and trailing 0xff as the wide format. Items already reads this stride. The extra 0x1400-only check in
  the objective reader rejected it. Both roe_objective_name and items_from_shared_names now pass.
- English basic message 828 in file 7027 consists of 7f 31 00 07 with no upgrade text. Resource ids
  97 and 98 have no file table entry. The retail alter_ego_upgrade_line expectation is unsatisfied
  on this installation. Its test remains unchanged.
