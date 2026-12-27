// tiny_vm: A computer in a few hundred bytes (one possible solution)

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

/// Where the program goes on after an instruction.
enum Next {
    At(usize),
    Halt,
}

/// Reads the `N` bytes at `at`. `first_chunk` gives an array, and never looks
/// behind the end.
fn operand<const N: usize>(program: &[u8], at: usize) -> Result<[u8; N], FaultKind> {
    program.get(at..).and_then(|rest| rest.first_chunk()).copied().ok_or(FaultKind::EndOfProgram)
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
        let mut at = 0;
        let mut fuel = fuel;
        loop {
            // The helpers only return a FaultKind. The position is added here,
            // in one place, so no instruction can forget it.
            let fault = |kind| Fault { at, kind };
            fuel = fuel.checked_sub(1).ok_or(fault(FaultKind::OutOfFuel))?;
            match self.step(program, at, &mut out).map_err(fault)? {
                Next::At(next) => at = next,
                Next::Halt => return Ok(fuel),
            }
        }
    }

    /// Executes the instruction at `at`.
    fn step(&mut self, program: &[u8], at: usize, out: &mut impl FnMut(i32)) -> Result<Next, FaultKind> {
        let [instruction] = operand(program, at)?;
        let behind = at + 1;
        let mut next = behind;
        match instruction {
            0 => return Ok(Next::Halt),
            1 => {
                self.push(i32::from_le_bytes(operand(program, behind)?))?;
                next += 4;
            }
            2 => self.calculate(|a, b| Ok(a.wrapping_add(b)))?,
            3 => self.calculate(|a, b| Ok(a.wrapping_sub(b)))?,
            4 => self.calculate(|a, b| Ok(a.wrapping_mul(b)))?,
            5 => self.calculate(|a, b| match b {
                0 => Err(FaultKind::DivideByZero),
                // A plain `/` panics for i32::MIN / -1.
                _ => Ok(a.wrapping_div(b)),
            })?,
            6 => {
                let top = self.pop()?;
                self.push(top)?;
                self.push(top)?;
            }
            7 => drop(self.pop()?),
            8 => next = u16::from_le_bytes(operand(program, behind)?).into(),
            9 => {
                let target = u16::from_le_bytes(operand(program, behind)?);
                next = if self.pop()? == 0 { target.into() } else { behind + 2 };
            }
            10 => {
                let [index] = operand(program, behind)?;
                let value = *self.variable(index)?;
                self.push(value)?;
                next += 1;
            }
            11 => {
                let [index] = operand(program, behind)?;
                let value = self.pop()?;
                *self.variable(index)? = value;
                next += 1;
            }
            12 => out(self.pop()?),
            other => return Err(FaultKind::UnknownInstruction(other)),
        }
        // A jump to nowhere needs no check here: the next step finds no
        // instruction and reports EndOfProgram.
        Ok(Next::At(next))
    }

    fn push(&mut self, value: i32) -> Result<(), FaultKind> {
        // `get_mut` instead of an index: the check can't be forgotten.
        *self.stack.get_mut(self.len).ok_or(FaultKind::StackOverflow)? = value;
        self.len += 1;
        Ok(())
    }

    fn pop(&mut self) -> Result<i32, FaultKind> {
        self.len = self.len.checked_sub(1).ok_or(FaultKind::StackUnderflow)?;
        Ok(self.stack[self.len])
    }

    fn calculate(&mut self, f: impl FnOnce(i32, i32) -> Result<i32, FaultKind>) -> Result<(), FaultKind> {
        let b = self.pop()?; // the number on top is the RIGHT one
        let a = self.pop()?;
        self.push(f(a, b)?)
    }

    fn variable(&mut self, index: u8) -> Result<&mut i32, FaultKind> {
        self.variables.get_mut(usize::from(index)).ok_or(FaultKind::UnknownVariable(index))
    }
}

impl<const STACK: usize> Default for Vm<STACK> {
    fn default() -> Self {
        Self::new()
    }
}
