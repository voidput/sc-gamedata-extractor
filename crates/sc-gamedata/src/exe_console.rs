//! Console variables and commands, read out of the game executable.
//!
//! `Bin64/StarCitizen.exe` registers every console variable and command through the
//! console interface (`gEnv->pConsole`), one virtual call per name, with the name, the
//! default, the flags and the help text as arguments. None of that is in `Data.p4k`, so
//! this module reads the calls themselves:
//!
//! 1. The eight `Register*` methods and the two `AddCommand` methods each log a distinct
//!    "already registered" message. The function holding a message is that method, and its
//!    address sits in the console's virtual table, which gives the method's slot. The table
//!    has no marker for where it starts, so the start is the one candidate under which the
//!    calls at those slots have the argument shapes the methods take.
//! 2. Every function that loads an identifier-like string into `rdx` (the name argument) is
//!    decoded front to back, following the values put in the argument registers and stack
//!    slots. A virtual call through a known slot on the console object is a registration.
//! 3. The flag names come from the function that prints them: a bit test on the flags
//!    register followed by the name it prints.
//!
//! What this cannot see: names built at run time (`i_tobiiProfile0.*`), names registered
//! from a table in a loop (`q_Shader*`), and a default that is computed rather than loaded
//! as a constant (left null). A function is walked in address order, not along its
//! branches, so an argument set on a branch that does not reach the call can be the one
//! reported.

use iced_x86::{
    Decoder, DecoderOptions, FlowControl, Instruction, InstructionInfoFactory, Mnemonic, OpAccess,
    OpKind, Register,
};
use std::collections::{BTreeMap, HashMap, HashSet};

/// The console methods a registration goes through, named as the executable's own
/// "already registered" messages name them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Method {
    RegisterString,
    RegisterInt,
    RegisterInt64,
    RegisterFloat,
    BindInt64,
    BindString,
    BindInt,
    BindFloat,
    AddCommandScript,
    AddCommandFunc,
}

const ANCHORS: &[(&str, Method)] = &[
    (
        "[CVARS]: [DUPLICATE] CXConsole::RegisterString(const char*): variable [%s] is already registered",
        Method::RegisterString,
    ),
    (
        "[CVARS]: [DUPLICATE] CXConsole::RegisterInt(): variable [%s] is already registered",
        Method::RegisterInt,
    ),
    (
        "[CVARS]: [DUPLICATE] CXConsole::RegisterInt64(): variable [%s] is already registered",
        Method::RegisterInt64,
    ),
    (
        "[CVARS]: [DUPLICATE] CXConsole::RegisterFloat(): variable [%s] is already registered",
        Method::RegisterFloat,
    ),
    (
        "[CVARS]: [DUPLICATE] CXConsole::Register(int64): variable [%s] is already registered",
        Method::BindInt64,
    ),
    (
        "[CVARS]: [DUPLICATE] CXConsole::Register(const char*): variable [%s] is already registered",
        Method::BindString,
    ),
    (
        "[CVARS]: [DUPLICATE] CXConsole::Register(int): variable [%s] is already registered",
        Method::BindInt,
    ),
    (
        "[CVARS]: [DUPLICATE] CXConsole::Register(float): variable [%s] is already registered",
        Method::BindFloat,
    ),
    (
        "[CVARS]: [DUPLICATE] CXConsole::AddCommand(): script command [%s] is already registered",
        Method::AddCommandScript,
    ),
    (
        "[CVARS]: [DUPLICATE] CXConsole::AddCommand(): console command [%s] is already registered",
        Method::AddCommandFunc,
    ),
];

/// The flag printer is found by this name, which no other function loads.
const FLAG_ANCHOR: &str = "WHITELIST_CONSOLE";

impl Method {
    /// `Register(name, T* variable, default, flags, help)`: the variable lives in game code.
    pub fn bound(self) -> bool {
        matches!(
            self,
            Self::BindInt | Self::BindFloat | Self::BindString | Self::BindInt64
        )
    }
    pub fn command(self) -> bool {
        matches!(self, Self::AddCommandFunc | Self::AddCommandScript)
    }
    pub fn value_type(self) -> &'static str {
        match self {
            Self::RegisterString | Self::BindString => "string",
            Self::RegisterInt | Self::BindInt => "int",
            Self::RegisterInt64 | Self::BindInt64 => "int64",
            Self::RegisterFloat | Self::BindFloat => "float",
            Self::AddCommandFunc | Self::AddCommandScript => "command",
        }
    }
}

/// A default as the registration call passes it.
#[derive(Debug, Clone, PartialEq)]
pub enum Default {
    Int(i64),
    Float(f64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CVar {
    pub name: String,
    pub method: Method,
    pub default: Option<Default>,
    /// The default was read from the variable's initial value in the executable's data
    /// (the call passes the variable itself), not from a constant in the call.
    pub default_static: bool,
    pub flags: Option<u32>,
    pub help: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub name: String,
    pub method: Method,
    /// The console line a script command runs.
    pub script: Option<String>,
    pub flags: Option<u32>,
    pub help: Option<String>,
}

#[derive(Debug, Default)]
pub struct ConsoleScan {
    pub cvars: Vec<CVar>,
    pub commands: Vec<Command>,
    /// Flag bit to the name the executable prints for it, ascending.
    pub flags: Vec<(u32, String)>,
    /// Registration calls whose object was not followed back to the console and whose
    /// arguments did not have a registration's shape; not in `cvars`/`commands`.
    pub skipped: usize,
}

struct Section {
    name: String,
    va: u64,
    vsize: u64,
    raw: usize,
    rsize: usize,
}

struct Image<'a> {
    bytes: &'a [u8],
    base: u64,
    sections: Vec<Section>,
}

fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?))
}
fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}
fn u64_at(b: &[u8], o: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(o..o + 8)?.try_into().ok()?))
}

impl<'a> Image<'a> {
    fn parse(bytes: &'a [u8]) -> Result<Self, String> {
        let bad = || "not a 64-bit Windows executable".to_string();
        if bytes.get(..2) != Some(b"MZ") {
            return Err(bad());
        }
        let pe = u32_at(bytes, 0x3c).ok_or_else(bad)? as usize;
        if bytes.get(pe..pe + 4) != Some(b"PE\0\0") || u16_at(bytes, pe + 4) != Some(0x8664) {
            return Err(bad());
        }
        let count = u16_at(bytes, pe + 6).ok_or_else(bad)? as usize;
        let opt = u16_at(bytes, pe + 20).ok_or_else(bad)? as usize;
        if u16_at(bytes, pe + 24) != Some(0x20b) {
            return Err(bad());
        }
        let base = u64_at(bytes, pe + 24 + 24).ok_or_else(bad)?;
        let mut sections = Vec::new();
        for i in 0..count {
            let o = pe + 24 + opt + 40 * i;
            let name = bytes.get(o..o + 8).ok_or_else(bad)?;
            let name = String::from_utf8_lossy(name)
                .trim_end_matches('\0')
                .to_string();
            let vsize = u64::from(u32_at(bytes, o + 8).ok_or_else(bad)?);
            let va = base + u64::from(u32_at(bytes, o + 12).ok_or_else(bad)?);
            let rsize = u32_at(bytes, o + 16).ok_or_else(bad)? as usize;
            let raw = u32_at(bytes, o + 20).ok_or_else(bad)? as usize;
            let rsize = rsize.min(bytes.len().saturating_sub(raw));
            sections.push(Section {
                name,
                va,
                vsize,
                raw,
                rsize,
            });
        }
        Ok(Self {
            bytes,
            base,
            sections,
        })
    }

    fn section(&self, name: &str) -> Result<&Section, String> {
        self.sections
            .iter()
            .find(|s| s.name == name)
            .ok_or_else(|| format!("executable has no {name} section"))
    }

    /// File offset of a virtual address backed by file bytes.
    fn offset(&self, va: u64) -> Option<usize> {
        self.sections.iter().find_map(|s| {
            let len = s.vsize.min(s.rsize as u64);
            (va >= s.va && va < s.va + len).then(|| s.raw + (va - s.va) as usize)
        })
    }

    /// Whether the address is inside a section at all (file-backed or zero-filled).
    fn mapped(&self, va: u64) -> bool {
        self.sections
            .iter()
            .any(|s| va >= s.va && va < s.va + s.vsize.max(s.rsize as u64))
    }

    fn slice(&self, s: &Section) -> &'a [u8] {
        let len = (s.vsize as usize).min(s.rsize);
        &self.bytes[s.raw..s.raw + len]
    }
}

/// A NUL-terminated UTF-8 string in read-only data, free of control characters other
/// than tab and line breaks.
fn cstr<'a>(img: &Image<'a>, rdata: &Section, va: u64) -> Option<&'a str> {
    if va < rdata.va || va >= rdata.va + rdata.vsize {
        return None;
    }
    let start = img.offset(va)?;
    let window = img.bytes.get(start..(start + 16384).min(img.bytes.len()))?;
    let end = window.iter().position(|&b| b == 0)?;
    let s = std::str::from_utf8(&window[..end]).ok()?;
    s.chars()
        .all(|c| !c.is_control() || matches!(c, '\t' | '\n' | '\r'))
        .then_some(s)
}

/// `^[A-Za-z][A-Za-z0-9_.]{1,120}$`
fn is_ident(s: &str) -> bool {
    let b = s.as_bytes();
    (2..=121).contains(&b.len())
        && b[0].is_ascii_alphabetic()
        && b.iter()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.'))
}

fn is_flag_name(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 2
        && b[0].is_ascii_uppercase()
        && b.iter()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == b'_')
}

/// One `.pdata` entry: a function, or a fragment chained to the one before it.
#[derive(Clone, Copy)]
struct Func {
    begin: u32,
    end: u32,
    chained: bool,
}

fn functions(img: &Image<'_>) -> Result<Vec<Func>, String> {
    let pdata = img.slice(img.section(".pdata")?);
    let mut raw: Vec<(u32, u32, u32)> = pdata
        .as_chunks::<12>()
        .0
        .iter()
        .filter_map(|c| Some((u32_at(c, 0)?, u32_at(c, 4)?, u32_at(c, 8)?)))
        .filter(|f| f.0 != 0 && f.1 > f.0)
        .collect();
    raw.sort_unstable();
    raw.dedup();
    Ok(raw
        .into_iter()
        .map(|(begin, end, unwind)| {
            // UNWIND_INFO byte 0: version in the low three bits, flags above;
            // UNW_FLAG_CHAININFO is 4.
            let chained = img
                .offset(img.base + u64::from(unwind))
                .and_then(|o| img.bytes.get(o))
                .is_some_and(|b| (b >> 3) & 4 != 0);
            Func {
                begin,
                end,
                chained,
            }
        })
        .collect())
}

struct Funcs<'a> {
    img: &'a Image<'a>,
    list: Vec<Func>,
}

impl Funcs<'_> {
    fn containing(&self, va: u64) -> Option<usize> {
        let rva = u32::try_from(va.checked_sub(self.img.base)?).ok()?;
        let i = self
            .list
            .partition_point(|f| f.begin <= rva)
            .checked_sub(1)?;
        (rva < self.list[i].end).then_some(i)
    }
    fn follows(&self, i: usize) -> bool {
        i > 0 && self.list[i].chained && self.list[i - 1].end == self.list[i].begin
    }
    /// The first fragment of the function `i` belongs to.
    fn head(&self, mut i: usize) -> usize {
        while self.follows(i) {
            i -= 1;
        }
        i
    }
    /// One past the last fragment of the function starting at `head`.
    fn tail(&self, head: usize) -> usize {
        let mut i = head + 1;
        while i < self.list.len() && self.follows(i) {
            i += 1;
        }
        i
    }
    fn code(&self, i: usize) -> Option<(&[u8], u64)> {
        let f = self.list[i];
        let va = self.img.base + u64::from(f.begin);
        let o = self.img.offset(va)?;
        let bytes = self.img.bytes.get(o..o + (f.end - f.begin) as usize)?;
        Some((bytes, va))
    }
}

/// What is known about a register or stack slot while walking a function.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Val {
    /// The address of something in the image (`lea r, [rip+x]`).
    Addr(u64),
    Imm(u64),
    F32(f32),
    F64(f64),
    /// A pointer loaded from a global (`mov r, [rip+x]`): an object.
    Global(u64),
    /// The virtual table of the object held in that global.
    VTable(u64),
    /// A method loaded from a table at this offset; the global when the table is known.
    Slot(i64, Option<u64>),
    /// A 32-bit value loaded from a global.
    Mem32(u64),
}

const RAX: usize = 0;
const RCX: usize = 1;
const RDX: usize = 2;
const R8: usize = 8;
const R9: usize = 9;
const XMM0: usize = 16;
const VOLATILE: [usize; 13] = [
    RAX,
    RCX,
    RDX,
    R8,
    R9,
    10,
    11,
    XMM0,
    XMM0 + 1,
    XMM0 + 2,
    XMM0 + 3,
    XMM0 + 4,
    XMM0 + 5,
];

/// Index of a register's full register: 0..16 general purpose, 16..32 vector.
fn reg_id(r: Register) -> Option<usize> {
    if r.is_gpr() {
        Some(r.full_register().number())
    } else if r.is_vector_register() {
        Some(r.number()).filter(|n| *n < 16).map(|n| XMM0 + n)
    } else {
        None
    }
}

/// A virtual call with an identifier in `rdx`, and the arguments around it.
struct Call {
    slot: i64,
    object: Option<u64>,
    name: String,
    r8: Option<Val>,
    r9: Option<Val>,
    xmm2: Option<Val>,
    xmm3: Option<Val>,
    s20: Option<Val>,
    s28: Option<Val>,
}

struct Walker<'a> {
    img: &'a Image<'a>,
    rdata: &'a Section,
    regs: [Option<Val>; 32],
    stack: HashMap<i64, Val>,
    info: InstructionInfoFactory,
    calls: Vec<Call>,
}

impl Walker<'_> {
    fn reset(&mut self) {
        self.regs = [None; 32];
        self.stack.clear();
    }

    fn reg(&self, r: Register) -> Option<Val> {
        reg_id(r).and_then(|i| self.regs[i])
    }

    /// `[base + disp]` with no index and not rip-relative.
    fn plain_mem(ins: &Instruction) -> Option<(Register, i64)> {
        (!ins.is_ip_rel_memory_operand()
            && ins.memory_base() != Register::None
            && ins.memory_index() == Register::None)
            .then(|| (ins.memory_base(), ins.memory_displacement64() as i64))
    }

    fn call(&mut self, ins: &Instruction) {
        let target = match ins.op0_kind() {
            OpKind::Memory => Self::plain_mem(ins).map(|(base, disp)| {
                let object = match self.reg(base) {
                    Some(Val::VTable(g)) => Some(g),
                    _ => None,
                };
                (disp, object)
            }),
            OpKind::Register => match self.reg(ins.op0_register()) {
                Some(Val::Slot(k, g)) => Some((k, g)),
                _ => None,
            },
            _ => None,
        };
        if let (Some((slot, object)), Some(Val::Addr(a))) = (target, self.regs[RDX])
            && let Some(name) = cstr(self.img, self.rdata, a).filter(|s| is_ident(s))
        {
            self.calls.push(Call {
                slot,
                object,
                name: name.to_string(),
                r8: self.regs[R8],
                r9: self.regs[R9],
                xmm2: self.regs[XMM0 + 2],
                xmm3: self.regs[XMM0 + 3],
                s20: self.stack.get(&0x20).copied(),
                s28: self.stack.get(&0x28).copied(),
            });
        }
        for r in VOLATILE {
            self.regs[r] = None;
        }
        self.stack.clear();
    }

    /// The value an instruction leaves in its register destination, when it is one this
    /// walk follows.
    fn result(&self, ins: &Instruction) -> Option<Val> {
        let ops = ins.op_count();
        let last = ops.checked_sub(1)?;
        match ins.mnemonic() {
            Mnemonic::Lea => ins
                .is_ip_rel_memory_operand()
                .then(|| Val::Addr(ins.ip_rel_memory_address())),
            Mnemonic::Mov | Mnemonic::Movzx | Mnemonic::Movsxd if ops == 2 => {
                match ins.op1_kind() {
                    OpKind::Register => self.reg(ins.op1_register()),
                    OpKind::Memory => {
                        let size = ins.memory_size().size();
                        if ins.is_ip_rel_memory_operand() {
                            match size {
                                8 => Some(Val::Global(ins.ip_rel_memory_address())),
                                4 => Some(Val::Mem32(ins.ip_rel_memory_address())),
                                _ => None,
                            }
                        } else if size == 8 {
                            let (base, disp) = Self::plain_mem(ins)?;
                            Some(match (disp, self.reg(base)) {
                                (0, Some(Val::Global(g))) => Val::VTable(g),
                                (k, Some(Val::VTable(g))) => Val::Slot(k, Some(g)),
                                (k, _) => Val::Slot(k, None),
                            })
                        } else {
                            None
                        }
                    }
                    OpKind::Immediate8
                    | OpKind::Immediate16
                    | OpKind::Immediate32
                    | OpKind::Immediate64
                    | OpKind::Immediate8to16
                    | OpKind::Immediate8to32
                    | OpKind::Immediate8to64
                    | OpKind::Immediate32to64 => Some(Val::Imm(ins.immediate(1))),
                    _ => None,
                }
            }
            Mnemonic::Xor
            | Mnemonic::Xorps
            | Mnemonic::Vxorps
            | Mnemonic::Pxor
            | Mnemonic::Vpxor => {
                let first = reg_id(ins.op0_register())?;
                let same = (0..ops).all(|i| {
                    ins.op_kind(i) == OpKind::Register && reg_id(ins.op_register(i)) == Some(first)
                });
                same.then_some(if first >= XMM0 {
                    Val::F32(0.0)
                } else {
                    Val::Imm(0)
                })
            }
            m @ (Mnemonic::Movss
            | Mnemonic::Vmovss
            | Mnemonic::Movsd
            | Mnemonic::Vmovsd
            | Mnemonic::Movaps
            | Mnemonic::Vmovaps
            | Mnemonic::Movups
            | Mnemonic::Vmovups) => match ins.op_kind(last) {
                OpKind::Memory if ins.is_ip_rel_memory_operand() => {
                    let o = self.img.offset(ins.ip_rel_memory_address())?;
                    match m {
                        Mnemonic::Movss | Mnemonic::Vmovss => {
                            u32_at(self.img.bytes, o).map(|v| Val::F32(f32::from_bits(v)))
                        }
                        Mnemonic::Movsd | Mnemonic::Vmovsd => {
                            u64_at(self.img.bytes, o).map(|v| Val::F64(f64::from_bits(v)))
                        }
                        _ => None,
                    }
                }
                OpKind::Register if ops == 2 => self.reg(ins.op_register(last)),
                _ => None,
            },
            _ => None,
        }
    }

    fn step(&mut self, ins: &Instruction) {
        match ins.flow_control() {
            FlowControl::Call | FlowControl::IndirectCall => return self.call(ins),
            FlowControl::Next => {}
            _ => return,
        }
        if ins.op_count() == 0 {
            return;
        }
        let dest = (ins.op0_kind() == OpKind::Register)
            .then(|| reg_id(ins.op0_register()))
            .flatten();
        let value = dest.and_then(|_| self.result(ins));
        // A write to a stack argument slot, before the register writes below change
        // what the source register holds.
        if ins.op0_kind() == OpKind::Memory
            && let Some((Register::RSP, k)) = Self::plain_mem(ins)
        {
            let stored = match (ins.mnemonic(), ins.op_count(), ins.op1_kind()) {
                (Mnemonic::Mov | Mnemonic::Movss | Mnemonic::Vmovss, 2, OpKind::Register) => {
                    self.reg(ins.op1_register())
                }
                (Mnemonic::Mov, 2, OpKind::Memory) => None,
                (Mnemonic::Mov, 2, _) => Some(Val::Imm(ins.immediate(1))),
                (Mnemonic::And, 2, kind) if kind != OpKind::Register && ins.immediate(1) == 0 => {
                    Some(Val::Imm(0))
                }
                _ => None,
            };
            let writes = matches!(
                self.info.info(ins).op0_access(),
                OpAccess::Write
                    | OpAccess::ReadWrite
                    | OpAccess::CondWrite
                    | OpAccess::ReadCondWrite
            );
            match stored {
                Some(v) => {
                    self.stack.insert(k, v);
                }
                None if writes => {
                    self.stack.remove(&k);
                }
                None => {}
            }
        }
        let written: Vec<usize> = self
            .info
            .info(ins)
            .used_registers()
            .iter()
            .filter(|u| {
                matches!(
                    u.access(),
                    OpAccess::Write
                        | OpAccess::CondWrite
                        | OpAccess::ReadWrite
                        | OpAccess::ReadCondWrite
                )
            })
            .filter_map(|u| reg_id(u.register()))
            .collect();
        for r in written {
            self.regs[r] = None;
        }
        if let (Some(d), Some(v)) = (dest, value) {
            self.regs[d] = Some(v);
        }
    }
}

/// Every `lea r64, [rip+x]` in code that points into read-only data: (site, register, target).
fn rip_leas(text: &[u8], text_va: u64, rdata: &Section) -> Vec<(u64, u8, u64)> {
    let mut out = Vec::new();
    if text.len() < 7 {
        return out;
    }
    for p in 0..text.len() - 6 {
        if text[p + 1] != 0x8d || (text[p] != 0x48 && text[p] != 0x4c) || text[p + 2] & 0xc7 != 5 {
            continue;
        }
        let disp = i32::from_le_bytes([text[p + 3], text[p + 4], text[p + 5], text[p + 6]]);
        let target = (text_va + p as u64 + 7).wrapping_add_signed(i64::from(disp));
        if target >= rdata.va && target < rdata.va + rdata.vsize {
            let reg = ((text[p] & 4) << 1) | ((text[p + 2] >> 3) & 7);
            out.push((text_va + p as u64, reg, target));
        }
    }
    out
}

/// Flag bit to printed name, from the function that prints a flag set.
fn flag_names(funcs: &Funcs<'_>, rdata: &Section, site: u64) -> BTreeMap<u32, String> {
    let mut names = BTreeMap::new();
    let Some(i) = funcs.containing(site) else {
        return names;
    };
    let head = funcs.head(i);
    let mut code = Vec::new();
    for f in head..funcs.tail(head) {
        if let Some((bytes, va)) = funcs.code(f) {
            let mut d = Decoder::with_ip(64, bytes, va, DecoderOptions::NONE);
            while d.can_decode() {
                code.push(d.decode());
            }
        }
    }
    // The flags sit in one register for the whole function: the one the bit tests use.
    let mut tested: HashMap<usize, usize> = HashMap::new();
    for ins in &code {
        if ins.mnemonic() == Mnemonic::Bt
            && ins.op0_kind() == OpKind::Register
            && let Some(r) = reg_id(ins.op0_register())
        {
            *tested.entry(r).or_default() += 1;
        }
    }
    let Some((&flags_reg, _)) = tested.iter().max_by_key(|(r, n)| (**n, usize::MAX - **r)) else {
        return names;
    };
    let on_flags = |ins: &Instruction, op: u32| {
        ins.op_kind(op) == OpKind::Register && reg_id(ins.op_register(op)) == Some(flags_reg)
    };
    let mut bit: Option<u32> = None;
    for (n, ins) in code.iter().enumerate() {
        match ins.mnemonic() {
            Mnemonic::Bt if on_flags(ins, 0) && ins.op1_kind() != OpKind::Register => {
                bit = 1u32.checked_shl(ins.immediate(1) as u32);
            }
            Mnemonic::Test if on_flags(ins, 0) && on_flags(ins, 1) => {
                // `test r, r` then a sign jump tests the top bit of that width.
                let sign = code
                    .get(n + 1)
                    .is_some_and(|next| matches!(next.mnemonic(), Mnemonic::Js | Mnemonic::Jns));
                if sign {
                    bit = 1u32.checked_shl(ins.op0_register().size() as u32 * 8 - 1);
                }
            }
            Mnemonic::Test if on_flags(ins, 0) && ins.op1_kind() != OpKind::Register => {
                let v = ins.immediate(1);
                if v.is_power_of_two() && v <= u64::from(u32::MAX) {
                    bit = Some(v as u32);
                }
            }
            Mnemonic::Lea
                if ins.op0_register() == Register::RDX && ins.is_ip_rel_memory_operand() =>
            {
                if let Some(b) = bit
                    && let Some(s) = cstr(funcs.img, rdata, ins.ip_rel_memory_address())
                        .filter(|s| is_flag_name(s))
                {
                    names.entry(b).or_insert_with(|| s.to_string());
                    bit = None;
                }
            }
            _ => {}
        }
    }
    names
}

fn text_of(img: &Image<'_>, rdata: &Section, v: Option<Val>) -> Option<String> {
    match v {
        Some(Val::Addr(a)) => cstr(img, rdata, a).map(str::to_string),
        _ => None,
    }
}

/// An `f32` as the shortest decimal that reads back to it (`0.025`, not `0.02500000037`).
fn f32_json(f: f32) -> Option<f64> {
    f.is_finite().then(|| f.to_string().parse().ok()).flatten()
}

fn imm_u32(v: Option<Val>) -> Option<u32> {
    match v {
        Some(Val::Imm(x)) => Some(x as u32),
        _ => None,
    }
}

/// Read the console registrations out of `StarCitizen.exe`.
pub fn scan(bytes: &[u8]) -> Result<ConsoleScan, String> {
    let img = Image::parse(bytes)?;
    let text_s = img.section(".text")?;
    let rdata = img.section(".rdata")?;
    let text = img.slice(text_s);
    let text_range = text_s.va..text_s.va + text_s.vsize;
    let funcs = Funcs {
        img: &img,
        list: functions(&img)?,
    };

    let anchors: HashMap<&str, Method> = ANCHORS.iter().copied().collect();
    let mut method_fn: HashMap<Method, u64> = HashMap::new();
    let mut flag_site = None;
    let mut wanted: HashSet<usize> = HashSet::new();
    for (site, reg, target) in rip_leas(text, text_s.va, rdata) {
        let Some(s) = cstr(&img, rdata, target) else {
            continue;
        };
        if let Some(m) = anchors.get(s) {
            if let Some(i) = funcs.containing(site) {
                let head = funcs.list[funcs.head(i)].begin;
                method_fn.entry(*m).or_insert(img.base + u64::from(head));
            }
        } else if s == FLAG_ANCHOR {
            flag_site.get_or_insert(site);
        } else if reg == 2
            && is_ident(s)
            && let Some(i) = funcs.containing(site)
        {
            wanted.insert(funcs.head(i));
        }
    }
    let missing: Vec<&str> = ANCHORS
        .iter()
        .filter(|(_, m)| !method_fn.contains_key(m))
        .map(|(s, _)| *s)
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "console methods not found in the executable (no code loads: {})",
            missing.join(" | ")
        ));
    }

    // Where each method's address sits in read-only data: its place in the console's
    // virtual table.
    let rbytes = img.slice(rdata);
    let by_fn: HashMap<u64, Method> = method_fn.iter().map(|(m, f)| (*f, *m)).collect();
    let mut at: HashMap<Method, u64> = HashMap::new();
    for (i, chunk) in rbytes.as_chunks::<8>().0.iter().enumerate() {
        let v = u64::from_le_bytes(*chunk);
        if let Some(m) = by_fn.get(&v) {
            at.entry(*m).or_insert(rdata.va + 8 * i as u64);
        }
    }
    if at.len() != ANCHORS.len() {
        return Err("console methods are not all in one virtual table".to_string());
    }
    let lowest = at.values().copied().min().unwrap_or(0);

    let mut heads: Vec<usize> = wanted.into_iter().collect();
    heads.sort_unstable();
    let mut w = Walker {
        img: &img,
        rdata,
        regs: [None; 32],
        stack: HashMap::new(),
        info: InstructionInfoFactory::new(),
        calls: Vec::new(),
    };
    let mut ins = Instruction::default();
    for head in heads {
        w.reset();
        for f in head..funcs.tail(head) {
            let Some((code, va)) = funcs.code(f) else {
                continue;
            };
            let mut d = Decoder::with_ip(64, code, va, DecoderOptions::NONE);
            while d.can_decode() {
                d.decode_out(&mut ins);
                if !ins.is_invalid() {
                    w.step(&ins);
                }
            }
        }
    }
    let calls = std::mem::take(&mut w.calls);

    let is_text =
        |v: Option<Val>| matches!(v, Some(Val::Addr(a)) if cstr(&img, rdata, a).is_some());
    let is_code = |v: Option<Val>| matches!(v, Some(Val::Addr(a)) if text_range.contains(&a));
    let is_imm = |v: Option<Val>| matches!(v, Some(Val::Imm(_)));
    // Whether a call's arguments are the ones the method takes.
    let shaped = |m: Method, c: &Call| match m {
        Method::AddCommandFunc => is_code(c.r8) && is_imm(c.r9) && is_text(c.s20),
        Method::AddCommandScript => false,
        Method::BindFloat => is_text(c.s28) && is_imm(c.s20) && matches!(c.xmm3, Some(Val::F32(_))),
        Method::BindInt => is_text(c.s28) && is_imm(c.s20) && is_imm(c.r9),
        _ if m.bound() => is_text(c.s28) && is_imm(c.s20) && !is_text(c.r8),
        _ => is_text(c.s20) && is_imm(c.r9),
    };

    // The table's first slot is not marked: take the start under which the calls fit.
    let mut scores: Vec<(usize, i64)> = (0..=128)
        .map(|k| {
            let first = 8 * k;
            let slots: HashMap<i64, Method> = at
                .iter()
                .map(|(m, a)| ((a - lowest) as i64 + first, *m))
                .collect();
            let score = calls
                .iter()
                .filter(|c| {
                    matches!(
                        slots.get(&c.slot),
                        Some(m @ (Method::BindInt | Method::BindFloat | Method::AddCommandFunc))
                            if shaped(*m, c)
                    )
                })
                .count();
            (score, first)
        })
        .collect();
    scores.sort_unstable_by(|a, b| b.cmp(a));
    let (best, first) = scores[0];
    if best < 100 || best < 3 * scores[1].0.max(1) {
        return Err(format!(
            "console virtual table start is ambiguous (best fit {best} calls, next {})",
            scores[1].0
        ));
    }
    let slots: HashMap<i64, Method> = at
        .iter()
        .map(|(m, a)| ((a - lowest) as i64 + first, *m))
        .collect();

    // The console is the object most registrations go through.
    let mut objects: HashMap<u64, usize> = HashMap::new();
    for c in &calls {
        if let (Some(_), Some(g)) = (slots.get(&c.slot), c.object) {
            *objects.entry(g).or_default() += 1;
        }
    }
    let console = objects
        .into_iter()
        .max_by_key(|(g, n)| (*n, u64::MAX - *g))
        .map(|(g, _)| g)
        .ok_or("no console registrations found in the executable")?;

    let mut scan = ConsoleScan {
        flags: flag_site
            .map(|s| flag_names(&funcs, rdata, s))
            .unwrap_or_default()
            .into_iter()
            .collect(),
        ..ConsoleScan::default()
    };
    let mut seen_vars: HashSet<String> = HashSet::new();
    let mut seen_cmds: HashSet<String> = HashSet::new();
    // Calls on the console first, so a name also matched by shape keeps the followed call.
    let (followed, rest): (Vec<&Call>, Vec<&Call>) =
        calls.iter().partition(|c| c.object == Some(console));
    for c in followed.into_iter().chain(rest) {
        let Some(&m) = slots.get(&c.slot) else {
            continue;
        };
        if c.object != Some(console) && !(c.object.is_none() && shaped(m, c)) {
            scan.skipped += 1;
            continue;
        }
        if m.command() {
            if seen_cmds.insert(c.name.to_lowercase()) {
                scan.commands.push(Command {
                    name: c.name.clone(),
                    method: m,
                    script: (m == Method::AddCommandScript)
                        .then(|| text_of(&img, rdata, c.r8))
                        .flatten(),
                    flags: imm_u32(c.r9),
                    help: text_of(&img, rdata, c.s20),
                });
            }
            continue;
        }
        if !seen_vars.insert(c.name.to_lowercase()) {
            continue;
        }
        let (value, flags, help) = if m.bound() {
            let v = if m == Method::BindFloat { c.xmm3 } else { c.r9 };
            (v, c.s20, c.s28)
        } else {
            let v = if m == Method::RegisterFloat {
                c.xmm2
            } else {
                c.r8
            };
            (v, c.r9, c.s20)
        };
        let mut default_static = false;
        let default = match (m.value_type(), value) {
            ("int", Some(Val::Imm(x))) => Some(Default::Int(i64::from(x as u32 as i32))),
            ("int64", Some(Val::Imm(x))) => Some(Default::Int(x as i64)),
            ("int", Some(Val::Mem32(a))) if img.mapped(a) => {
                default_static = true;
                // Past the file-backed part of a section the memory starts as zero.
                let v = img.offset(a).and_then(|o| u32_at(bytes, o)).unwrap_or(0);
                Some(Default::Int(i64::from(v as i32)))
            }
            ("float", Some(Val::F32(f))) => f32_json(f).map(Default::Float),
            ("float", Some(Val::F64(f))) if f.is_finite() => Some(Default::Float(f)),
            ("string", Some(Val::Addr(a))) => {
                cstr(&img, rdata, a).map(|s| Default::Text(s.to_string()))
            }
            _ => None,
        };
        scan.cvars.push(CVar {
            name: c.name.clone(),
            method: m,
            default,
            default_static,
            flags: imm_u32(flags),
            help: text_of(&img, rdata, help),
        });
    }
    let key = |s: &str| (s.to_lowercase(), s.to_string());
    scan.cvars.sort_by_key(|c| key(&c.name));
    scan.commands.sort_by_key(|c| key(&c.name));
    Ok(scan)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_and_flag_names() {
        assert!(is_ident("r_VSync"));
        assert!(is_ident("pl_pit.forceSoftwareCursor"));
        assert!(!is_ident("r"));
        assert!(!is_ident("9lives"));
        assert!(!is_ident("has space"));
        assert!(is_flag_name("WHITELIST_CONSOLE"));
        assert!(!is_flag_name("Usage"));
        assert!(!is_flag_name("A"));
    }

    #[test]
    fn floats_keep_their_short_form() {
        assert_eq!(f32_json(0.025), Some(0.025));
        assert_eq!(f32_json(55.0), Some(55.0));
        assert_eq!(f32_json(f32::NAN), None);
    }

    #[test]
    fn rejects_what_is_not_an_executable() {
        assert!(scan(b"not an exe").is_err());
        assert!(scan(&[]).is_err());
    }

    #[test]
    fn register_ids_fold_sub_registers() {
        assert_eq!(reg_id(Register::R9D), Some(R9));
        assert_eq!(reg_id(Register::DL), Some(RDX));
        assert_eq!(reg_id(Register::XMM3), Some(XMM0 + 3));
        assert_eq!(reg_id(Register::YMM3), Some(XMM0 + 3));
        assert_eq!(reg_id(Register::RIP), None);
    }
}
