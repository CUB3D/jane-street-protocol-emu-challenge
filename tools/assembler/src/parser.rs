use anyhow::Context;
use nom::bytes::complete::tag;
use nom::character::complete::{alphanumeric1, not_line_ending, space0, space1};
use nom::character::streaming::line_ending;
use nom::character::{digit1, none_of};
use nom::combinator::{complete, opt};
use nom::error::ErrorKind;
use nom::multi::{many0, many1};
use nom::{IResult, Parser};
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Define {
    pub name: String,
    pub val: String,
}

impl Define {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("@define")(i)?;
        let (i, _) = space1(i)?;
        let (i, name) = alphanumeric1(i)?;
        let (i, _) = space1(i)?;
        let (i, val) = alphanumeric1(i)?;

        Ok((i, Self { name: name.to_string(), val: val.to_string() }))
    }
}

#[derive(Debug)]
pub struct Comment {
    pub val: String,
}

impl Comment {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("#")(i)?;
        let (i, val) = not_line_ending(i)?;

        Ok((i, Self { val: val.to_string() }))
    }
}

#[derive(Debug)]
pub struct Label {
    pub val: String,
}

impl Label {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, val) = alphanumeric1(i)?;
        let (i, _) = tag(":")(i)?;

        Ok((i, Self { val: val.to_string() }))
    }
}

#[derive(Debug)]
pub struct Blank;

impl Blank {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = line_ending(i)?;

        Ok((i, Self ))
    }
}

#[derive(Debug, Clone)]
pub enum Loop {
    Forever,
    Limited(String),
}

impl Loop {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("loop(").parse(i)?;

        let (i, res) = if let Ok((i, _)) = tag::<&str, &str, nom::error::Error<&str>>("forever").parse(i) {
            (i, Self::Forever)
        } else if let Ok((i, d)) = digit1::<&str, nom::error::Error<&str>>().parse(i) {
            (i, Self::Limited(d.to_string()))
        } else {
            return Err(nom::Err::Failure(nom::error::Error::new(i, ErrorKind::Tag)));
        };
        let (i, _) = tag(")").parse(i)?;

        Ok((i, res))
    }
}

#[derive(Debug, Clone)]
pub struct Out {
    pin: String,
    val: String,
}

impl Out {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("out(").parse(i)?;
        let (i, pin) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(",").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, val) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            pin: pin.iter().collect::<String>(),
            val: val.to_string(),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct Push {
    pin: String,
    val: String,
}

impl Push {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("push(").parse(i)?;
        let (i, pin) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(",").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, val) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            pin: pin.iter().collect::<String>(),
            val: val.to_string(),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct Pull {
    pin: String,
    val: String,
}

impl Pull {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("pull(").parse(i)?;
        let (i, pin) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(",").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, val) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            pin: pin.iter().collect::<String>(),
            val: val.to_string(),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct Special {
    pin: String,
    val: String,
}

impl Special {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("special(").parse(i)?;
        let (i, pin) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(",").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, val) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            pin: pin.iter().collect::<String>(),
            val: val.to_string(),
        }))
    }
}



#[derive(Debug, Clone)]
pub struct Lsl {
    dest: String,
    src: String,
    arg8: String,
}

impl Lsl {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, dest) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("=").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("lsl(").parse(i)?;
        let (i, src1) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(",").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, src2) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            src: src1.iter().collect::<String>(),
            dest: dest.to_string(),
            arg8: src2.to_string(),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct Lsr {
    dest: String,
    src: String,
    arg8: String,
}

impl Lsr {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, dest) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("=").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("shr(").parse(i)?;
        let (i, src1) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(",").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, src2) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            src: src1.iter().collect::<String>(),
            dest: dest.to_string(),
            arg8: src2.to_string(),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct RotateLeft {
    dest: String,
    src: String,
    arg8: String,
}

impl RotateLeft {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, dest) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("=").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("rotl(").parse(i)?;
        let (i, src1) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(",").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, src2) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            src: src1.iter().collect::<String>(),
            dest: dest.to_string(),
            arg8: src2.to_string(),
        }))
    }
}


#[derive(Debug, Clone)]
pub struct RotateRight {
    dest: String,
    src: String,
    arg8: String,
}

impl RotateRight {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, dest) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("=").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("rotr(").parse(i)?;
        let (i, src1) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(",").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, src2) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            src: src1.iter().collect::<String>(),
            dest: dest.to_string(),
            arg8: src2.to_string(),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct Goto {
    dest: String,
}

impl Goto {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("goto(").parse(i)?;
        let (i, dest) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            dest: dest.iter().collect::<String>(),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct Dump {
    dest: String,
}

impl Dump {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("dump(").parse(i)?;
        let (i, dest) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            dest: dest.iter().collect::<String>(),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct Sleep {
    amt: String,
}

impl Sleep {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("sleep(").parse(i)?;
        let (i, dest) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            amt: dest.iter().collect::<String>(),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct Set {
    dest: String,
    arg8: String,
}

impl Set {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, reg) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("=").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, val) = alphanumeric1(i)?;

        Ok((i, Self {
            dest: reg.to_string(),
            arg8: val.to_string(),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct In {
    pins: String,
    val: String,
}

impl In {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, val) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("=").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("in(").parse(i)?;
        let (i, pins) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = tag(")").parse(i)?;

        Ok((i, Self {
            pins: pins.iter().collect::<String>(),
            val: val.to_string(),
        }))
    }
}

#[derive(Debug, Copy, Clone)]
pub enum IfCond {
    Eq,
    Ne,
    Lt,
    Gt
}

impl IfCond {
    fn take(i: &str) -> IResult<&str, Self> {
        if let Ok((i, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("eq")).parse(i) {
            Ok((i, Self::Eq))
        } else if let Ok((i, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("ne")).parse(i) {
            Ok((i, Self::Ne))
        } else if let Ok((i, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("lt")).parse(i) {
            Ok((i, Self::Lt))
        } else if let Ok((i, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("gt")).parse(i) {
            Ok((i, Self::Gt))
        } else {
            Err(nom::Err::Failure(nom::error::Error::new(i, ErrorKind::Tag)))
        }
    }
}

#[derive(Debug, Clone)]
pub struct If {
    pub arg0: String,
    pub cond: IfCond,
    pub dest: String,
    pub arg1: String,
}

impl If {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("if.").parse(i)?;
        let (i, cond) = IfCond::take(i)?;
        let (i, _) = tag("(").parse(i)?;
        let (i, reg) = many1(none_of("(),}{")).parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(",").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, comp) = alphanumeric1(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag(")").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("goto").parse(i)?;
        let (i, _) = space0(i)?;
        let (i, _) = tag("<").parse(i)?;
        let (i, dest) = alphanumeric1(i)?;
        let (i, _) = tag(">").parse(i)?;


        Ok((i, Self {
            arg0: reg.iter().collect(),
            dest: dest.to_string(),
            cond,
            arg1: comp.to_string(),
        }))
    }
}

#[derive(Default)]
pub struct ValueParser {
    pub defs: BTreeMap<String, String>,
    pub label_pos: BTreeMap<String, usize>,
    pub second_pass: bool,
}

impl ValueParser {
    pub fn resolve_value(&self, x: &str) -> anyhow::Result<u32> {
        if let Some(s) = x.strip_prefix("@") {
            return self.resolve_value(self.defs.get(s).context(format!("missing define for {x}"))?);
        }

        let r = if let Some(s) = x.strip_prefix("0b") {
            u32::from_str_radix(s, 2).context(format!("invalid binary value: {}", x))?
        } else if let Some(s) = x.strip_prefix("0x") {
            u32::from_str_radix(s, 16).context(format!("invalid hex value: {}", x))?
        } else {
            x.parse().context(format!("Unknown value: {}", x))?
        };
        Ok(r)
    }

    pub fn resolve_reg(&self, i: &str) -> anyhow::Result<u32> {
        if let Ok((_, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("zero")).parse(i) {
            Ok(0)
        } else if let Ok((_, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("r1")).parse(i) {
            Ok(1)
        } else if let Ok((_, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("r2")).parse(i) {
            Ok(2)
        } else if let Ok((_, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("r3")).parse(i) {
            Ok(3)
        } else if let Ok((_, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("r4")).parse(i) {
            Ok(4)
        } else if let Ok((_, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("r5")).parse(i) {
            Ok(5)
        } else if let Ok((_, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("r6")).parse(i) {
            Ok(6)
        } else if let Ok((_, Some(_))) = opt(tag::<&str, &str, nom::error::Error<&str>>("r7")).parse(i) {
            Ok(7)
        } else {
            anyhow::bail!("Unknown register: {}", i)
        }
    }

    pub fn resolve_label(&self, i: &str) -> anyhow::Result<u32> {
        if self.second_pass {
            Ok(*self.label_pos.get(i).unwrap() as u32)
        } else {
            // Come back later when we've seen all the labels
            Ok(0)
        }
    }
}

#[derive(Debug, Clone)]
pub enum Instruction {
    Out(Out),
    In(In),
    Goto(Goto),
    If(If),
    Lsl(Lsl),
    Lsr(Lsr),
    RotateLeft(RotateLeft),
    RotateRight(RotateRight),
    Set(Set),
    Loop(Loop),
    Sleep(Sleep),
    Special(Special),
    Push(Push),
    Pull(Pull),
    Dump(Dump),
}

impl Instruction {
    fn take(i: &str) -> IResult<&str, Self> {
        if let Ok((i, lop)) = Loop::take(i) {
            Ok((i, Self::Loop(lop)))
        } else if let Ok((i, o)) = Out::take(i) {
                Ok((i, Self::Out(o)))
        } else if let Ok((i, o)) = In::take(i) {
            Ok((i, Self::In(o)))
        } else if let Ok((i, o)) = Goto::take(i) {
            Ok((i, Self::Goto(o)))
        } else if let Ok((i, o)) = Lsl::take(i) {
            Ok((i, Self::Lsl(o)))
        } else if let Ok((i, o)) = Lsr::take(i) {
            Ok((i, Self::Lsr(o)))
        } else if let Ok((i, o)) = RotateLeft::take(i) {
            Ok((i, Self::RotateLeft(o)))
        } else if let Ok((i, o)) = RotateRight::take(i) {
            Ok((i, Self::RotateRight(o)))
        } else if let Ok((i, o)) = If::take(i) {
            Ok((i, Self::If(o)))
        } else if let Ok((i, o)) = Sleep::take(i) {
            Ok((i, Self::Sleep(o)))
        } else if let Ok((i, o)) = Set::take(i) {
            Ok((i, Self::Set(o)))
        } else if let Ok((i, o)) = Dump::take(i) {
            Ok((i, Self::Dump(o)))
        } else if let Ok((i, o)) = Special::take(i) {
            Ok((i, Self::Special(o)))
        } else if let Ok((i, o)) = Push::take(i) {
            Ok((i, Self::Push(o)))
        } else if let Ok((i, o)) = Pull::take(i) {
            Ok((i, Self::Pull(o)))
        } else {
            Err(nom::Err::Failure(nom::error::Error::new(i, ErrorKind::Tag)))
        }
    }

    fn encode(&self, vp: &ValueParser) -> anyhow::Result<InstructionGen> {
        #[allow(clippy::identity_op)]
        let r: u32 = match self {
            Self::Lsl(x) => 0b0001u32 | (vp.resolve_value(&x.src)? << 4) | (vp.resolve_value(&x.dest)? << 8) | (vp.resolve_value(&x.arg8)? << 12),
            Self::Out(x) => 0b1011u32 | (vp.resolve_value(&x.val)? << 4) | (vp.resolve_value(&x.pin)? << 12),
            Self::Sleep(x) => 0b0000u32 | (vp.resolve_value(&x.amt)? << 4),
            Self::Set(x) => {
                if let Ok(val) = vp.resolve_value(&x.arg8) {
                    0b1110u32 | (0b0011 << 4) | (vp.resolve_reg(&x.dest)? << 8) | (val << 12)
                } else {
                    // assume Setting a reg
                    0b1110u32 | (0b0011 << 4) | (vp.resolve_reg(&x.dest)? << 8) | (vp.resolve_reg(&x.arg8)? << 12)
                }
            },
            Self::Loop(Loop::Forever) => 0b1101u32,
            Self::Loop(Loop::Limited(d)) => 0b1101u32 | (vp.resolve_value(d)? << 12),
            Self::If(x) => {
                match x.cond {
                    IfCond::Eq => 0b0110u32 | (vp.resolve_reg(&x.arg0)? << 4) | (vp.resolve_reg(&x.arg1)? << 8) | (vp.resolve_label(&x.dest)? << 12),
                    IfCond::Ne => 0b0111u32 | (vp.resolve_reg(&x.arg0)? << 4) | (vp.resolve_reg(&x.arg1)? << 8) | (vp.resolve_label(&x.dest)? << 12),
                    IfCond::Lt => 0b1000u32 | (vp.resolve_reg(&x.arg0)? << 4) | (vp.resolve_reg(&x.arg1)? << 8) | (vp.resolve_label(&x.dest)? << 12),
                    IfCond::Gt => 0b1001u32 | (vp.resolve_reg(&x.arg0)? << 4) | (vp.resolve_reg(&x.arg1)? << 8) | (vp.resolve_label(&x.dest)? << 12),
                }
            }

            //TODO: untested
            Self::Lsr(x) => 0b0010u32 | (vp.resolve_value(&x.src)? << 4) | (vp.resolve_value(&x.dest)? << 8) | (vp.resolve_value(&x.arg8)? << 12),
            Self::RotateLeft(x) => 0b0011u32 | (vp.resolve_value(&x.src)? << 4) | (vp.resolve_value(&x.dest)? << 8) | (vp.resolve_value(&x.arg8)? << 12),
            Self::RotateRight(x) => 0b0100u32 | (vp.resolve_value(&x.src)? << 4) | (vp.resolve_value(&x.dest)? << 8) | (vp.resolve_value(&x.arg8)? << 12),
            Self::Goto(x) => 0b1101u32 | (0b0010 << 4) | (vp.resolve_label(&x.dest)? << 8),
            Self::In(x) => 0b1010u32 | (vp.resolve_value(&x.val)? << 4) | (vp.resolve_value(&x.pins)? << 12),
            Self::Dump(x) => 0b0101u32 | (vp.resolve_label(&x.dest)? << 4),
            Self::Push(x) => 0b1110u32 | (0b0001u32 << 4) | (vp.resolve_value(&x.val)? << 8) | (vp.resolve_value(&x.pin)? << 12),
            Self::Pull(x) => 0b1110u32 | (0b0000u32 << 4) | (vp.resolve_value(&x.val)? << 8) | (vp.resolve_value(&x.pin)? << 12),
            Self::Special(x) => 0b1101u32 | (vp.resolve_value(&x.val)? << 4) | (vp.resolve_value(&x.pin)? << 12),
        };

        let needs_regen = matches!(self, Self::If(_) | Self::Goto(_));

        Ok(InstructionGen {
            val: r,
            needs_regen,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Packet {
    instructions: Vec<Instruction>,
    pub loop0: bool,
}

impl Packet {
    fn take(i: &str) -> IResult<&str, Self> {
        let (i, _) = tag("{").parse(i)?;
        let (i, _) = space0(i)?;

        let mut instructions = Vec::new();

        let (i, ins) = Instruction::take(i)?;
        instructions.push(ins);

        fn sub_pkt(i: &str) -> IResult<&str, Instruction> {
            let (i, _) = space0(i)?;
            let (i, _) = tag("||").parse(i)?;
            let (i, _) = space0(i)?;
            let (i, ins) = Instruction::take(i)?;
            Ok((i, ins))
        }
        let i = if let Ok((i, sub)) = sub_pkt(i) {
            instructions.push(sub);
            i
        } else {
            i
        };
        let i = if let Ok((i, sub)) = sub_pkt(i) {
            instructions.push(sub);
            i
        } else {
            i
        };


            let (i, _) = space0(i)?;
        let (i, _) = tag("}").parse(i)?;

        let (i, loop0) = opt(tag(".loop0")).parse(i)?;

        Ok((i, Self {
            instructions,
            loop0: loop0.is_some(),
        } ))
    }

    pub fn encode(&self, vp: &ValueParser) -> anyhow::Result<PacketGen> {
        let mut res = 0u64;

        // flags
        if self.loop0 {
            res |= 1;
        }

        let mut needs_regen = false;

        // ins
        for (x, p) in self.instructions.iter().enumerate() {
            let g = p.encode(vp).context(format!("failed to encode instruction: {:?}", p))?;
            needs_regen |= g.needs_regen;
            res |= (g.val as u64) << (20*x + 4)
        }

        Ok(PacketGen {
            val: res,
            needs_regen,
        })
    }
}

pub struct PacketGen {
    pub val: u64,
    pub needs_regen: bool,
}

pub struct InstructionGen {
    val: u32,
    needs_regen: bool,
}

#[derive(Debug)]
pub enum Stmt {
    Define(Define),
    Comment(Comment),
    Label(Label),
    Blank,
    Packet(Packet),
}

impl Stmt {
    fn take(i: &str) -> IResult<&str, Stmt> {
        println!("e: '{i}'");

        if i.is_empty() {
            return Err(nom::Err::Error(nom::error::Error::new(i, ErrorKind::Eof)));
        }

        let (i, stmt) = if let Ok((i, def)) = Define::take(i) {
            (i, Stmt::Define(def))
        } else if let Ok((i, def)) = Comment::take(i) {
            (i, Stmt::Comment(def))
        } else if let Ok((i, def)) = Label::take(i) {
            (i, Stmt::Label(def))
        } else if let Ok((i, _)) = Blank::take(i) {
            (i, Stmt::Blank)
        } else if let Ok((i, p)) = Packet::take(i) {
            (i, Stmt::Packet(p))
        } else {
            println!("e: {i}");
            return Err(nom::Err::Failure(nom::error::Error::new(i, ErrorKind::Alpha)));
        };

        // EoF after stmt
        if i.is_empty() {
            return Ok((i, stmt));
        }

        let (i, _) = opt(line_ending).parse(i)?;

        Ok((i, stmt))
    }
}

#[derive(Debug)]
pub struct Ast(pub Vec<Stmt>);

pub fn take_ast(i: &str) -> anyhow::Result<Ast> {
    match complete(many0(Stmt::take)).parse(i) {
        Ok((_, stmt)) => Ok(Ast(stmt)),
        Err(e) => {
            anyhow::bail!("failed to parse AST: {e:?}")
        }
    }
}

