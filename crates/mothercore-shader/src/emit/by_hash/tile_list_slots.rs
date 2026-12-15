// The entries of TV_GenerateTiles' tile lists in by_hash::CODE, which says why: each lane adds
// its one tile to the list's count and takes the slot the count had. First the list of the
// tiles no local light reaches, then the list of the others.
[
    &[
        0x7E0A_0281, // 6a8 v_mov_b32 v5, 1
        0xE0C8_4000, // 6ac buffer_atomic_add v5, s[36:39], 0 glc (the title's at 0x6dc)
        0x8009_0500, // 6b0
        0xBF8C_3F70, // 6b4 s_waitcnt 0x3f70 (0x6f0): v5 is the slot
        // 6b8..704 s_nop 0
    ],
    &[
        0x7E0A_0281, // 70c v_mov_b32 v5, 1
        0xE0C8_4020, // 710 buffer_atomic_add v5, s[36:39], 0 offset:32 glc (0x740)
        0x8009_0500, // 714
        0xF420_008E, // 718 s_buffer_load_dword s2, s[28:31], 0xbc (0x74c): the buffer's length
        0xFA00_00BC, // 71c
        0xBF8C_3F70, // 720 s_waitcnt 0x3f70 (0x75c): v5 is the slot, counted from the end
        // 724..770 s_nop 0
    ],
]
