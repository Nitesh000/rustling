// tiny_vm: A computer in a few hundred bytes
//
// How do you change what a device does without a new firmware? Many devices
// (and the Linux kernel, and smart cards) contain a small virtual machine that
// runs programs made of bytes. Such a program can come from anywhere, so the
// machine must survive EVERY sequence of bytes: no panic, no endless loop.
//
// This one calculates with a stack: `2 + 3` is "push 2, push 3, add".
//
//     byte  name   behind it   what it does
//     0     HALT               ends the program
//     1     PUSH   i32         puts a number on the stack
//     2     ADD                takes b, then a, and puts a + b
//     3     SUB                takes b, then a, and puts a - b
//     4     MUL                takes b, then a, and puts a * b
//     5     DIV                takes b, then a, and puts a / b
//     6     DUP                puts the top number once more
//     7     DROP               throws the top number away
//     8     JUMP   u16         goes on at this position of the program
//     9     JZ     u16         takes a number, and jumps if it is 0
//     10    LOAD   u8          puts the value of variable 0 to 3
//     11    STORE  u8          takes a number and stores it in a variable
//     12    OUT                takes a number and gives it to `out`
//
// - Numbers with more than one byte are little endian.
// - Calculations wrap around on overflow, also i32::MIN / -1.
// - Every instruction costs 1 fuel, HALT too. No fuel left: `OutOfFuel`.
// - An error reports the position of the instruction that caused it. If the
//   program ends without HALT, that is `EndOfProgram` at the position where the
//   next instruction should have been. If the bytes behind an instruction are
//   missing, it is `EndOfProgram` at the position of that instruction.
// - The stack and the variables survive an error, and also the next `run`.
//   So the caller can look at them, or go on.
//
// YOUR TASK: write `run`, with as many helpers as you like. No heap: the crate
// doesn't even have `alloc`. If an instruction could fail for several reasons,
// the tests don't care which one you report.
//
// Check it:  cargo run -- check tiny_vm
// Stuck?     cargo run -- hint tiny_vm

#![no_std]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaultKind {
    StackOverflow,
    StackUnderflow,
    DivideByZero,
    UnknownInstruction(u8),
    UnknownVariable(u8),
    EndOfProgram,
    OutOfFuel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fault {
    /// The position of the instruction in the program.
    pub at: usize,
    pub kind: FaultKind,
}

/// A machine with room for `STACK` numbers.
pub struct Vm<const STACK: usize> {
    stack: [i32; STACK],
    len: usize,
    variables: [i32; 4],
}

impl<const STACK: usize> Vm<STACK> {
    pub const fn new() -> Self {
        Vm { stack: [0; STACK], len: 0, variables: [0; 4] }
    }

    /// The numbers on the stack, the top one is the last.
    pub fn stack(&self) -> &[i32] {
        &self.stack[..self.len]
    }

    pub fn variables(&self) -> &[i32; 4] {
        &self.variables
    }

    /// Runs a program from its first byte until HALT. Returns the fuel that is
    /// left.
    pub fn run(&mut self, program: &[u8], fuel: u32, mut out: impl FnMut(i32)) -> Result<u32, Fault> {
        // TODO
        out(0);
        todo!("run {program:?} with {fuel} fuel")
    }
}

impl<const STACK: usize> Default for Vm<STACK> {
    fn default() -> Self {
        Self::new()
    }
}
