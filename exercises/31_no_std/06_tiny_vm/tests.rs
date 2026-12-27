use tiny_vm::{Fault, FaultKind, Vm};

const HALT: u8 = 0;
const ADD: u8 = 2;
const SUB: u8 = 3;
const MUL: u8 = 4;
const DIV: u8 = 5;
const DUP: u8 = 6;
const DROP: u8 = 7;
const OUT: u8 = 12;

fn push(n: i32) -> Vec<u8> {
    let mut bytes = vec![1];
    bytes.extend(n.to_le_bytes());
    bytes
}

fn jump(to: u16) -> Vec<u8> {
    [&[8][..], &to.to_le_bytes()].concat()
}

fn jz(to: u16) -> Vec<u8> {
    [&[9][..], &to.to_le_bytes()].concat()
}

fn load(variable: u8) -> Vec<u8> {
    vec![10, variable]
}

fn store(variable: u8) -> Vec<u8> {
    vec![11, variable]
}

fn program(parts: &[Vec<u8>]) -> Vec<u8> {
    parts.concat()
}

/// Runs a program on a new machine with room for 4 numbers.
fn run(program: &[u8]) -> (Result<u32, Fault>, Vec<i32>, Vec<i32>) {
    let mut vm = Vm::<4>::new();
    let mut printed = vec![];
    let result = vm.run(program, 1000, |n| printed.push(n));
    (result, printed, vm.stack().to_vec())
}

fn fault(at: usize, kind: FaultKind) -> Result<u32, Fault> {
    Err(Fault { at, kind })
}

#[track_caller]
fn check_math(a: i32, b: i32, op: u8, want: i32) {
    let (result, _, stack) = run(&program(&[push(a), push(b), vec![op, HALT]]));
    assert_eq!(result, Ok(996), "4 instructions cost 4 fuel");
    assert_eq!(stack, [want], "{a} and {b} with the instruction {op}");
}

#[test]
fn calculates() {
    check_math(2, 3, ADD, 5);
    check_math(2, 3, SUB, -1);
    check_math(-4, 3, MUL, -12);
    check_math(-7, 2, DIV, -3);
    check_math(1, 0x0102_0304, MUL, 0x0102_0304);
}

#[test]
fn overflow_wraps_around() {
    check_math(i32::MAX, 1, ADD, i32::MIN);
    check_math(i32::MIN, 1, SUB, i32::MAX);
    check_math(1 << 30, 4, MUL, 0);
    check_math(i32::MIN, -1, DIV, i32::MIN);
}

#[test]
fn dup_drop_and_out() {
    let (result, printed, stack) = run(&program(&[push(7), push(8), vec![DUP, OUT, DROP, DUP, OUT, HALT]]));
    assert_eq!(result, Ok(992));
    assert_eq!(printed, [8, 7]);
    assert_eq!(stack, [7]);
}

#[test]
fn a_loop_counts_down() {
    // n = 3; while n != 0 { out(n); n = n - 1 }
    let code = program(&[
        push(3),    // 0
        store(0),   // 5
        load(0),    // 7: the loop starts here
        jz(28),     // 9
        load(0),    // 12
        vec![OUT],  // 14
        load(0),    // 15
        push(1),    // 17
        vec![SUB],  // 22
        store(0),   // 23
        jump(7),    // 25
        vec![HALT], // 28
    ]);
    let (result, printed, stack) = run(&code);
    assert_eq!(printed, [3, 2, 1]);
    assert!(stack.is_empty());
    assert_eq!(result, Ok(1000 - 2 - 3 * 9 - 2 - 1), "every instruction costs 1");
}

#[test]
fn an_endless_loop_runs_out_of_fuel() {
    let (result, ..) = run(&jump(0));
    assert_eq!(result, fault(0, FaultKind::OutOfFuel));
    let mut vm = Vm::<4>::new();
    assert_eq!(vm.run(&[HALT], 0, |_| ()), fault(0, FaultKind::OutOfFuel), "HALT costs 1 fuel, too");
    assert_eq!(vm.run(&[HALT], 1, |_| ()), Ok(0));
}

#[test]
fn stack_faults() {
    assert_eq!(run(&program(&[push(1), vec![ADD]])).0, fault(5, FaultKind::StackUnderflow));
    for op in [ADD, DUP, DROP, OUT] {
        assert_eq!(run(&[op, HALT]).0, fault(0, FaultKind::StackUnderflow), "instruction {op} on an empty stack");
    }
    assert_eq!(run(&jz(0)).0, fault(0, FaultKind::StackUnderflow));
    assert_eq!(run(&store(0)).0, fault(0, FaultKind::StackUnderflow));

    let full = program(&[push(1), vec![DUP, DUP, DUP]]);
    assert_eq!(run(&[&full[..], &[HALT]].concat()).2, [1; 4], "4 numbers fit into a stack of 4");
    let (result, _, stack) = run(&[&full[..], &[DUP]].concat());
    assert_eq!(result, fault(8, FaultKind::StackOverflow));
    assert_eq!(stack, [1; 4], "the stack is still there after a fault");
}

#[test]
fn division_by_zero() {
    let (result, ..) = run(&program(&[push(1), push(0), vec![DIV, HALT]]));
    assert_eq!(result, fault(10, FaultKind::DivideByZero));
}

#[test]
fn broken_programs() {
    assert_eq!(run(&[13]).0, fault(0, FaultKind::UnknownInstruction(13)));
    assert_eq!(run(&[]).0, fault(0, FaultKind::EndOfProgram));
    assert_eq!(run(&push(5)).0, fault(5, FaultKind::EndOfProgram), "HALT is missing");
    assert_eq!(run(&[1, 0, 0]).0, fault(0, FaultKind::EndOfProgram), "PUSH needs 4 more bytes");
    assert_eq!(run(&[8, 0]).0, fault(0, FaultKind::EndOfProgram), "JUMP needs 2 more bytes");
    assert_eq!(run(&jump(500)).0, fault(500, FaultKind::EndOfProgram), "there is no instruction at 500");
    assert_eq!(run(&load(4)).0, fault(0, FaultKind::UnknownVariable(4)));
    assert_eq!(run(&program(&[push(1), store(255)])).0, fault(5, FaultKind::UnknownVariable(255)));
}

#[test]
fn the_state_survives_between_runs() {
    let mut vm = Vm::<4>::new();
    vm.run(&program(&[push(40), store(2), push(2), vec![HALT]]), 10, |_| ()).unwrap();
    assert_eq!((vm.stack(), vm.variables()), (&[2][..], &[0, 0, 40, 0]));
    vm.run(&program(&[load(2), vec![ADD, HALT]]), 10, |_| ()).unwrap();
    assert_eq!(vm.stack(), [42]);
}

#[test]
fn survives_any_bytes() {
    // Pseudo-random programs, the same in every run.
    let mut state = 1u32;
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    };
    for _ in 0..20_000 {
        // Small bytes are more often valid instructions.
        let code: Vec<u8> = (0..next() % 40).map(|_| if next() < 200 { next() % 14 } else { next() }).collect();
        let _ = Vm::<3>::new().run(&code, 200, |_| ()); // it must come back without a panic
    }
}

#[test]
fn a_machine_without_a_stack() {
    let mut vm = Vm::<0>::new();
    assert_eq!(vm.run(&push(1), 10, |_| ()), fault(0, FaultKind::StackOverflow));
}
