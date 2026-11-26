use crate::cli::Args;
use crate::parser::{Ast, Packet, Stmt, ValueParser, take_ast};
use clap::Parser;

mod cli;
mod parser;

pub struct RegenEntry {
    pkt: Packet,
    addr: usize,
}

#[derive(Default)]
pub struct CodeGen {
    pub vp: ValueParser,
    pub regen: Vec<RegenEntry>,
}
impl CodeGen {
    pub fn generate(&mut self, ast: &Ast) -> anyhow::Result<Vec<u64>> {
        let mut out = Vec::new();
        for s in &ast.0 {
            match s {
                Stmt::Blank => {}
                Stmt::Comment(_) => {}
                Stmt::Define(d) => {
                    self.vp.defs.insert(d.name.to_string(), d.val.to_string());
                }
                Stmt::Packet(pp) => {
                    let p = pp.encode(&self.vp)?;
                    out.push(p.val);

                    if p.needs_regen {
                        self.regen.push(RegenEntry {
                            addr: out.len() - 1,
                            pkt: pp.clone(),
                        })
                    }
                }
                Stmt::Label(l) => {
                    self.vp.label_pos.insert(l.val.clone(), out.len());
                }
            }
        }

        self.vp.second_pass = true;

        for regen in &self.regen {
            let p = regen.pkt.encode(&self.vp)?;
            out[regen.addr] = p.val;
        }

        Ok(out)
    }
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let input = std::fs::read_to_string(&args.input_file)?;
    let ast = take_ast(&input)?;

    let mut g = CodeGen::default();
    let o = g.generate(&ast)?;
    let mut out = Vec::new();
    for x in o {
        out.extend_from_slice(&x.to_le_bytes());
    }

    std::fs::write(&args.output_file, &out)?;

    Ok(())
}
