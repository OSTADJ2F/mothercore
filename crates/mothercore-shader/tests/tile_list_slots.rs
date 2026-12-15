// Runs the replaced slot reservations of the water tile generator (`by_hash::CODE`) on made-up
// thread groups whose lanes come out of the light loop in any order and any company.
use mothercore_shader::gfx10::{self, Cache, Fields, Instruction, Operand};

const SLOTS: [&[u32]; 2] = include!("../src/emit/by_hash/tile_list_slots.rs");
/// The bytes each stretch replaces (0x6a8..0x704, 0x70c..0x770).
const ROOM: [usize; 2] = [0x704 - 0x6a8, 0x770 - 0x70c];
/// Where each list's count lies in the record buffer.
const COUNT: [u16; 2] = [0, 32];

fn decode(list: usize) -> Vec<Instruction> {
    // the decoder goes on to the program's end: s_endpgm, taken off again
    let words = SLOTS[list].iter().copied().chain([0xbf81_0000]);
    let bytes: Vec<_> = words.flat_map(u32::to_le_bytes).collect();
    let mut code = gfx10::decode(&bytes).unwrap();
    assert_eq!(code.pop().unwrap().name(), Some("s_endpgm"));
    code
}

/// The shared memory the stretches touch: the two counts and the buffer's length.
struct Memory {
    counts: [u32; 2],
    length: u32,
}

/// What one lane has after the stretch: v5 and s2. Panics on an instruction that asks anything
/// of the other lanes, or that the replacement has no business with.
fn run_lane(code: &[Instruction], memory: &mut Memory) -> (u32, Option<u32>) {
    let v5 = Operand::Vector { reg: 5, dwords: 1 };
    let (mut slot, mut length, mut waited) = (None, None, false);
    for inst in code {
        match (inst.name().unwrap(), inst.fields(false)) {
            ("v_mov_b32", Fields::Valu(v)) => {
                assert_eq!(v.dst, Some(v5));
                assert_eq!(v.src, [Operand::Const(129)]); // the constant 1
                slot = Some(1);
            }
            ("buffer_atomic_add", Fields::Buffer { data, rsrc, soffset, offset, offen, idxen, cache, .. }) => {
                assert_eq!(data, Some(v5));
                assert_eq!(rsrc, Operand::Scalar { code: 36, dwords: 4 });
                assert_eq!(soffset, Operand::Const(128)); // the constant 0
                assert!(!offen && !idxen);
                assert_eq!(cache, Cache { glc: true, ..Cache::default() }); // the old count comes back
                let count = &mut memory.counts[COUNT.iter().position(|&at| at == offset).unwrap()];
                let old = *count;
                *count += slot.unwrap();
                slot = Some(old);
                waited = false;
            }
            ("s_buffer_load_dword", Fields::Smem { data, base, offset, .. }) => {
                assert_eq!(data, Some(Operand::Scalar { code: 2, dwords: 1 }));
                assert_eq!(base, Operand::Scalar { code: 28, dwords: 4 });
                assert_eq!(offset, 0xbc);
                length = Some(memory.length);
            }
            ("s_waitcnt", Fields::Sopp { imm }) => {
                assert_eq!(imm, 0x3f70); // the atomic's return
                waited = true;
            }
            (name, _) => panic!("{name} at {:#x}", inst.offset),
        }
    }
    assert!(waited, "the count is read before it is back");
    (slot.unwrap(), length)
}

#[test]
fn the_replacements_fit_the_stretches_they_replace() {
    for list in 0..2 {
        assert!(SLOTS[list].len() * 4 <= ROOM[list], "list {list}");
        // no branch: every lane that enters a stretch leaves at its end
        assert!(decode(list).iter().all(|i| !i.name().unwrap().contains("branch")));
    }
}

#[test]
fn every_tile_gets_a_slot_of_its_own_however_the_lanes_leave_the_loop() {
    let code = [decode(0), decode(1)];
    let mut random = 0x9E37_79B9_7F4A_7C15_u64;
    let mut next = |below: usize| {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        (random >> 33) as usize % below
    };
    for lit_of_8 in 0..=8 {
        const TILES: usize = 40 * 64;
        let mut memory = Memory { counts: [0; 2], length: TILES as u32 };
        let mut buffer = vec![None; TILES];
        let mut tiles = [0_u32; 2];
        // the lanes of all groups, in an order no wave of them keeps to
        let mut lanes: Vec<usize> = (0..TILES).collect();
        for i in (1..TILES).rev() {
            lanes.swap(i, next(i + 1));
        }
        for tile in lanes {
            let list = usize::from(next(8) < lit_of_8);
            let (v5, s2) = run_lane(&code[list], &mut memory);
            // v_xad_u32 v5, v5, -1, s2 at 0x774, for the second list alone
            let slot = match list {
                0 => v5,
                _ => (v5 ^ u32::MAX).wrapping_add(s2.unwrap()),
            };
            let place = &mut buffer[slot as usize];
            assert_eq!(*place, None, "tile {tile} on another's slot {slot}");
            *place = Some(tile);
            tiles[list] += 1;
        }
        assert_eq!(memory.counts, tiles, "the groups dispatched over the lists");
        assert!(buffer.iter().all(Option::is_some), "a slot below the counts holds no tile");
    }
}
