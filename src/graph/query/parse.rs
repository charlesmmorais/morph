use super::{error, Result};
use serde_json::Value;
use std::{collections::BTreeMap, ops::RangeInclusive};

#[derive(Clone,Debug)]
pub(super) enum Expr {
    Property(usize,String), Id(usize), Label(usize), PageRank(usize), Louvain(usize),
    Path, Edges, Length, Star,
}

#[derive(Clone,Copy,PartialEq)]
pub(super) enum Op { Count, Sum, Min, Max, Avg }

pub(super) struct Column {
    pub title: String,
    pub expr: Expr,
    pub op: Option<Op>,
}

pub(super) struct Test(pub Expr,pub String,pub Value);

pub(super) struct Query {
    pub labels: Vec<Option<String>>,
    pub sources: Vec<usize>,
    pub incoming: Vec<bool>,
    pub depth: Option<RangeInclusive<usize>>,
    pub tests: Vec<Test>,
    pub columns: Vec<Column>,
    pub limit: usize,
}

fn lex(input: &str) -> Result<Vec<String>> {
    if input.len()>16384 { return Err(error("query exceeds 16384 bytes")); }
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() { continue; }
        let mut s = c.to_string();
        if c=='\'' {
            loop {
                match chars.next() {
                    Some('\'') if chars.next_if_eq(&'\'').is_some() => s.push('\''),
                    Some('\'') => break,
                    Some(x) => s.push(x),
                    None => return Err(error("unterminated string")),
                }
            }
        } else if c.is_alphanumeric() || c=='_' {
            while let Some(x) = chars.next_if(|x| x.is_alphanumeric() || *x=='_') { s.push(x); }
        } else if "()[]:.,-*<>!=;".contains(c) {
            if let Some(x) = chars.next_if(|x| matches!((c,*x),
                ('<','-')|('-','>')|('.','.')|('<','>')|('<'|'>'|'!','='))) { s.push(x); }
        } else { return Err(error("unexpected character")); }
        tokens.push(s);
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<String>,
    pos: usize,
    aliases: BTreeMap<String,usize>,
}

impl Parser {
    fn eat(&mut self,s:&str) -> bool {
        if self.tokens.get(self.pos).is_some_and(|v| v.eq_ignore_ascii_case(s)) {
            self.pos+=1; true
        } else { false }
    }
    fn require(&mut self,s:&str) -> Result<()> {
        if self.eat(s) { Ok(()) } else { Err(error(format!("expected {s} at token {}",self.pos+1))) }
    }
    fn take(&mut self) -> Result<String> {
        let t = self.tokens.get(self.pos).ok_or_else(|| error("unexpected end of query"))?;
        self.pos+=1;
        Ok(t.clone())
    }
    fn name(&mut self) -> Result<String> {
        let t = self.take()?;
        if !t.starts_with(|c:char| c=='_' || c.is_alphabetic()) { return Err(error("expected identifier")); }
        Ok(t)
    }
    fn number(&mut self) -> Result<usize> {
        self.take()?.parse().map_err(|_|error("expected unsigned integer"))
    }
    fn binding(&mut self, pos:usize) -> Result<Option<String>> {
        if self.tokens.get(self.pos).is_some_and(|t| !matches!(t.as_str(),":"|")"|"]"|"*")) {
            let name = self.name()?;
            if self.aliases.insert(name,pos).is_some() { return Err(error("duplicate alias")); }
        }
        if self.eat(":") { Ok(Some(self.name()?)) } else { Ok(None) }
    }
    fn resolve(&self,s:&str) -> Result<usize> {
        self.aliases.get(s).copied().ok_or_else(|| error(format!("unknown alias {s}")))
    }
    fn expr(&mut self) -> Result<Expr> {
        let name = self.name()?;
        if self.eat(".") { return Ok(Expr::Property(self.resolve(&name)?,self.name()?)); }
        self.require("(")?;
        let op = name.to_ascii_uppercase();
        let expr = match op.as_str() {
            "PATH" => Expr::Path, "EDGES" => Expr::Edges, "LENGTH" => Expr::Length,
            _ => {
                let alias = self.name()?;
                let i = self.resolve(&alias)?;
                match op.as_str() {
                    "ID" => Expr::Id(i), "LABEL" => Expr::Label(i),
                    "PAGERANK" if i%2==0 => Expr::PageRank(i),
                    "LOUVAIN" if i%2==0 => Expr::Louvain(i),
                    _ => return Err(error("invalid function or argument")),
                }
            }
        };
        self.require(")")?;
        Ok(expr)
    }
    fn literal(&mut self) -> Result<Value> {
        if self.eat("true") { return Ok(Value::Bool(true)); }
        if self.eat("false") { return Ok(Value::Bool(false)); }
        let neg = self.eat("-");
        let mut s = self.take()?;
        if neg { s.insert(0,'-'); }
        if let Some(text)=s.strip_prefix('\'') { return Ok(Value::String(text.to_owned())); }
        if self.eat(".") { s.push('.'); s.push_str(&self.take()?); }
        if let Ok(n)=s.parse::<i64>() { return Ok(n.into()); }
        if let Ok(n)=s.parse::<u64>() { return Ok(n.into()); }
        if s.contains('.') && s.chars().all(|x| x.is_ascii_digit() || x=='.' || x=='-') {
            if let Ok(n)=s.parse::<f64>() { if n.is_finite() { return Ok(n.into()); } }
        }
        Err(error("expected a literal"))
    }
    fn column(&mut self) -> Result<Column> {
        let start = self.pos;
        let op = if self.tokens.get(start+1).is_some_and(|s| s=="(") {
            match self.tokens[start].to_ascii_uppercase().as_str() {
                "COUNT"=>Some(Op::Count), "SUM"=>Some(Op::Sum), "AVG"=>Some(Op::Avg),
                "MIN"=>Some(Op::Min), "MAX"=>Some(Op::Max), _=>None,
            }
        } else { None };
        let expr = if let Some(kind)=op {
            self.pos+=2;
            let e = if kind==Op::Count && self.eat("*") {Expr::Star} else {self.expr()?};
            self.require(")")?;
            e
        } else { self.expr()? };
        let title = if self.eat("AS") { self.name()? } else { self.tokens[start..self.pos].concat() };
        Ok(Column {title,expr,op})
    }
    fn parse(mut self) -> Result<Query> {
        self.require("MATCH")?;
        self.require("(")?;
        let mut labels = vec![self.binding(0)?];
        self.require(")")?;
        let mut incoming = Vec::new();
        let mut depth = None;
        let mut sources = Vec::new();
        let mut joined = false;
        loop {
            let mut source = labels.len()-1;
            let join = self.eat(",");
            if join {
                if incoming.is_empty() || depth.is_some() {return Err(error("expected fixed path before join"));}
                self.require("(")?;
                let name=self.name()?;
                source=self.resolve(&name)?;
                if source%2!=0 {return Err(error("join requires a vertex"));}
                self.require(")")?;
                joined=true;
            }
            let reverse = self.eat("<-");
            if !reverse && !self.eat("-") {
                if join {return Err(error("expected edge after shared vertex"));}
                break;
            }
            sources.push(source);
            if incoming.len()>=8 || depth.is_some() { return Err(error("invalid path length")); }
            incoming.push(reverse);
            self.require("[")?;
            labels.push(self.binding(labels.len())?);
            if self.eat("*") {
                if incoming.len()!=1 || self.aliases.values().any(|&i| i==1) {
                    return Err(error("use one anonymous variable-length edge"));
                }
                let lo = self.number()?;
                let hi = if self.eat("..") { self.number()? } else { lo };
                if lo==0 || lo>hi || hi>8 { return Err(error("expected 1 <= depth <= 8")); }
                depth=Some(lo..=hi);
            }
            self.require("]")?;
            self.require(if reverse {"-"} else {"->"})?;
            self.require("(")?;
            labels.push(self.binding(labels.len())?);
            self.require(")")?;
        }
        let mut tests = Vec::new();
        if self.eat("WHERE") {
            loop {
                let lhs=self.expr()?;
                if matches!(lhs,Expr::Path|Expr::Edges) { return Err(error("expected scalar filter")); }
                let (op,v) = if self.eat("IS") {
                    let neg=self.eat("NOT");
                    self.require("NULL")?;
                    (if neg {"notnull"} else {"null"}.to_owned(),Value::Null)
                } else {
                    let op=self.take()?;
                    if !matches!(op.as_str(),"="|"!="|"<>"|">"|">="|"<"|"<=") {
                        return Err(error("invalid comparison"));
                    }
                    (op,self.literal()?)
                };
                tests.push(Test(lhs,op,v));
                if tests.len()>32 {return Err(error("too many predicates")); }
                if !self.eat("AND") { break; }
            }
        }
        self.require("RETURN")?;
        let mut columns=vec![self.column()?];
        while self.eat(",") {
            if columns.len()>=32 {return Err(error("too many columns")); }
            columns.push(self.column()?);
        }
        if joined && columns.iter().any(|c| matches!(c.expr,Expr::Path)) {
            return Err(error("PATH is undefined for joined patterns"));
        }
        let limit=if self.eat("LIMIT") {self.number()?} else {10000};
        if limit>10000 {return Err(error("LIMIT exceeds 10000")); }
        self.eat(";");
        if self.pos!=self.tokens.len() {return Err(error("unexpected trailing tokens")); }
        Ok(Query {labels,sources,incoming,depth,tests,columns,limit})
    }
}

pub(super) fn parse(s:&str) -> Result<Query> {
    Parser {tokens:lex(s)?,pos:0,aliases:BTreeMap::new()}.parse()
}
