//! Bounded, read-only pattern matching on MORPH012.
mod parse;
use super::{Graph,Layout,Reader,Value as Property};
use parse::{Expr,Op,Query,Test};
use serde_json::{json,Value};
use std::{cmp::Ordering,collections::BTreeMap,io};

type Result<T> = io::Result<T>;
fn error(s:impl Into<String>) -> io::Error { io::Error::new(io::ErrorKind::InvalidInput,s.into()) }

#[derive(Debug)]
pub struct Output {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub plan: String,
    pub inspected: usize,
    pub matched: usize,
    pub truncated: bool,
}

struct Scores {
    rank: BTreeMap<u64,f64>,
    groups: BTreeMap<u64,u64>,
}

impl Scores {
    fn new(g:&Graph,q:&Query) -> Result<Self> {
        let mut result=Self {rank:BTreeMap::new(),groups:BTreeMap::new()};
        let mut fields=q.columns.iter().map(|c| &c.expr).chain(q.tests.iter().map(|t| &t.0));
        let rank=fields.clone().any(|e| matches!(e,Expr::PageRank(_)));
        let groups=fields.any(|e| matches!(e,Expr::Louvain(_)));
        if rank || groups {
            let net=g.network();
            if rank {
                let r=net.pagerank(0.85,1e-10,200)?;
                if !r.converged {return Err(error("PageRank did not converge")); }
                result.rank=r.scores.into_iter().collect();
            }
            if groups {
                let p=net.louvain(100)?;
                if !p.converged {return Err(error("Louvain did not converge")); }
                for group in p.groups {
                    let first=group[0];
                    for id in group {result.groups.insert(id,first);}
                }
            }
        }
        Ok(result)
    }
}

struct Binding<'a> {
    graph:&'a Graph,
    scores:&'a Scores,
    path:&'a [usize],
    variable:bool,
}

impl Binding<'_> {
    fn eval(&self,e:&Expr) -> Value {
        let slot = match e {
            Expr::Path=>return Value::Array(self.path.iter().step_by(2)
                .map(|&i| self.graph.vertices[i].id.into()).collect()),
            Expr::Edges=>return Value::Array(self.path.iter().skip(1).step_by(2)
                .map(|&i| self.graph.edges[i].id.into()).collect()),
            Expr::Length=>return (self.path.len()/2).into(),
            Expr::Star=>return true.into(),
            Expr::Id(i)|Expr::Label(i)|Expr::Property(i,_)|Expr::PageRank(i)|Expr::Louvain(i)=>*i,
        };
        let index=self.path[if self.variable && slot==2 {self.path.len()-1} else {slot}];
        let (id,a)=if slot%2==0 {
            let v=&self.graph.vertices[index]; (v.id,&v.attrs)
        } else {
            let edge=&self.graph.edges[index]; (edge.id,&edge.attrs)
        };
        match e {
            Expr::Id(_)=>id.into(),
            Expr::Label(_)=>a.label.clone().into(),
            Expr::PageRank(_)=>self.scores.rank[&id].into(),
            Expr::Louvain(_)=>self.scores.groups[&id].into(),
            Expr::Property(_,name)=>{
                let Ok(i)=a.properties.binary_search_by(|(key,_)| key.cmp(name)) else {return Value::Null};
                match &a.properties[i].1 {
                    Property::Null=>Value::Null, Property::Integer(n)=>(*n).into(),
                    Property::Text(s)=>s.clone().into(), Property::Bool(b)=>(*b).into(),
                    Property::Reference(n)=>json!({"ref":n}),
                }
            }
            _=>unreachable!()
        }
    }
}

// Avoid rounding large integer IDs when comparing with decimal literals.
fn number_order(x:&serde_json::Number,y:&serde_json::Number) -> Option<Ordering> {
    match (x.as_i128(),y.as_i128()) {
        (Some(u),Some(v))=>Some(u.cmp(&v)),
        (None,None)=>x.as_f64()?.partial_cmp(&y.as_f64()?),
        (Some(u),None)=>{
            let v=y.as_f64()?;
            let order=u.cmp(&(v as i128));
            if order.is_eq() {0.0f64.partial_cmp(&v.fract())} else {Some(order)}
        }
        (None,Some(_))=>number_order(y,x).map(Ordering::reverse),
    }
}

fn compare(a:&Value,op:&str,b:&Value) -> bool {
    if op=="null" {return a.is_null();}
    if op=="notnull" {return !a.is_null();}
    let order=match (a,b) {
        (Value::Number(x),Value::Number(y))=>number_order(x,y),
        (Value::String(x),Value::String(y))=>Some(x.cmp(y)),
        (Value::Bool(x),Value::Bool(y))=>Some(x.cmp(y)),
        _=>None,
    };
    let Some(o)=order else {return false};
    match op {
        "="=>o==Ordering::Equal,"!="|"<>"=>o!=Ordering::Equal,
        ">"=>o.is_gt(),">="=>o.is_ge(),"<"=>o.is_lt(),"<="=>o.is_le(),_=>false
    }
}

#[derive(Default)]
struct State { count:u64, total:i128, min:i64, max:i64 }

impl State {
    fn add(&mut self,op:Op,v:&Value) -> Result<()> {
        if v.is_null() {return Ok(());}
        if op!=Op::Count {
            let x=v.as_i64().ok_or_else(|| error("numeric aggregates require signed integers"))?;
            if self.count==0 { self.min=x; self.max=x; }
            self.min=self.min.min(x);
            self.max=self.max.max(x);
            self.total+=x as i128;
        }
        self.count+=1;
        Ok(())
    }
    fn finish(&self,op:Op) -> Result<Value> {
        Ok(match op {
            Op::Count=>self.count.into(),
            _ if self.count==0=>Value::Null,
            Op::Sum=>i64::try_from(self.total).map_err(|_|error("SUM overflow"))?.into(),
            Op::Avg=>(self.total as f64/self.count as f64).into(),
            Op::Min=>self.min.into(), Op::Max=>self.max.into(),
        })
    }
}

#[derive(Default)]
struct Results {
    raw:Vec<(Vec<usize>,Vec<Value>)>,
    groups:BTreeMap<String,(Vec<Value>,Vec<State>)>,
    inspected:usize,
    matched:usize,
    bytes:usize,
}

impl Results {
    fn record(&mut self,q:&Query,b:Binding<'_>) -> Result<()> {
        for Test(e,op,v) in &q.tests {
            if !compare(&b.eval(e),op,v) {return Ok(());}
        }
        self.matched+=1;
        if self.matched>100000 {return Err(error("match budget exceeded"));}
        let values: Vec<_>=q.columns.iter().map(|c| b.eval(&c.expr)).collect();
        if q.columns.iter().any(|c| c.op.is_some()) {
            let key:Vec<_>=q.columns.iter().zip(&values).filter_map(|(c,v)| c.op.is_none().then_some(v)).collect();
            let k=serde_json::to_string(&key)?;
            if !self.groups.contains_key(&k) {
                self.bytes+=k.len()+serde_json::to_vec(&values)?.len();
                if self.groups.len()>=10000 {return Err(error("group budget exceeded"));}
            }
            let (_,states)=self.groups.entry(k).or_insert_with(||(values.clone(),
                (0..values.len()).map(|_|State::default()).collect()));
            for ((c,v),s) in q.columns.iter().zip(&values).zip(states) {
                if let Some(op)=c.op {s.add(op,v)?;}
            }
        } else {
            self.bytes+=serde_json::to_vec(&values)?.len();
            self.raw.push((b.path.to_vec(),values));
        }
        if self.bytes>16<<20 {return Err(error("result budget exceeded"));}
        Ok(())
    }

    fn finish(mut self,q:Query,plan:String) -> Result<Output> {
        self.raw.sort_unstable_by(|a,b| a.0.cmp(&b.0));
        let mut rows:Vec<_>=self.raw.into_iter().map(|(_,v)| v).collect();
        if self.groups.is_empty() && q.columns.iter().all(|c| c.op.is_some()) {
            self.groups.insert(String::new(),(vec![Value::Null;q.columns.len()],
                (0..q.columns.len()).map(|_|State::default()).collect()));
        }
        for (_, (mut values,states)) in self.groups {
            for ((v,s),c) in values.iter_mut().zip(states).zip(&q.columns) {
                if let Some(op)=c.op { *v=s.finish(op)?; }
            }
            rows.push(values);
        }
        let truncated=rows.len()>q.limit;
        rows.truncate(q.limit);
        Ok(Output {columns:q.columns.into_iter().map(|c|c.title).collect(),rows,plan,
            inspected:self.inspected,matched:self.matched,truncated})
    }
}

struct Plan<'a> {
    reader:&'a Reader,
    q:&'a Query,
    scores:Scores,
    reverse:bool,
    temp:[Option<Vec<Vec<u32>>>;2],
}

impl Plan<'_> {
    fn indexed(&self,incoming:bool) -> bool {
        matches!((self.reader.layout,incoming),(Layout::Csr,false)|(Layout::Csc,true))
    }

    fn prepare(&mut self) -> Result<String> {
        if self.q.incoming.is_empty() {return Ok("vertex scan".into());}
        let mut steps=Vec::new();
        for &arrow in &self.q.incoming {
            let incoming=arrow^self.reverse;
            let name=if incoming {"CSC"} else {"CSR"};
            if self.indexed(incoming) {steps.push(name.into());continue;}
            let tmp=&mut self.temp[incoming as usize];
            if tmp.is_none() {
                let g=&self.reader.graph;
                let mut index=vec![Vec::new();g.vertices.len()];
                for (k,e) in g.edges.iter().enumerate() {
                    let id=if incoming {e.dst} else {e.src};
                    index[g.position(id)?].push(k as u32);
                }
                *tmp=Some(index);
            }
            steps.push(format!("temporary {name}"));
        }
        if self.reverse {steps.reverse();}
        Ok(format!("{}: {}",if self.reverse {"backward"} else {"forward"},steps.join(", ")))
    }

    fn walk(&self,depth:usize,path:&mut Vec<usize>,result:&mut Results) -> Result<()> {
        let g=&self.reader.graph;
        let step=path.len()/2;
        let i=*path.last().unwrap();
        let pos=if self.reverse {depth-step} else {step};
        let variable=self.q.depth.is_some();
        let node=if variable && pos==depth {2} else {2*pos};
        if (!variable || pos==0 || pos==depth) &&
            self.q.labels[node].as_ref().is_some_and(|l| l!=&g.vertices[i].attrs.label) {return Ok(());}
        if step==depth {
            if self.reverse {path.reverse();}
            let r=result.record(self.q,Binding{graph:g,scores:&self.scores,path,variable});
            if self.reverse {path.reverse();}
            return r;
        }
        let k=if variable {0} else if self.reverse {pos-1} else {pos};
        let incoming=self.q.incoming[k]^self.reverse;
        let slots=if let Some(index)=&self.temp[incoming as usize] {index[i].as_slice()} else {
            &self.reader.slots[self.reader.offsets[i] as usize..self.reader.offsets[i+1] as usize]
        };
        for &s in slots {
            result.inspected+=1;
            if result.inspected>5000000 {return Err(error("edge inspection budget exceeded"));}
            let e=&g.edges[s as usize];
            if self.q.labels[2*k+1].as_ref().is_some_and(|l| l!=&e.attrs.label)
                || path.iter().skip(1).step_by(2).any(|&x| x==s as usize) {continue;}
            let j=g.position(if incoming {e.src} else {e.dst})?;
            path.extend([s as usize,j]);
            self.walk(depth,path,result)?;
            path.truncate(path.len()-2);
        }
        Ok(())
    }
}

impl Reader {
    /// Return a deterministic table or an error. LIMIT applies after aggregation.
    pub fn query(&self,text:&str) -> Result<Output> {
        let q=parse::parse(text)?;
        let n=q.incoming.len();
        let stored_in=self.layout==Layout::Csc;
        let aligned=q.incoming.iter().filter(|&&d| d==stored_in).count();
        let anchor=|slot| q.tests.iter().find_map(|test| match test {
            Test(Expr::Id(i),op,v) if *i==slot && op=="=" => v.as_u64(),
            _=>None,
        });
        let (left,right)=(anchor(0),anchor(2*n));
        let reverse=match (left,right) {
            (None,Some(_))=>true,
            (Some(_),None)=>false,
            _=>self.layout!=Layout::EdgeList && 2*aligned<n,
        };
        let seed=if reverse {right} else {left};
        let mut plan=Plan {reader:self,q:&q,scores:Scores::new(&self.graph,&q)?,
            reverse,temp:[None,None]};
        let mut description=plan.prepare()?;
        let starts=if let Some(id)=seed {
            description.push_str(" (ID lookup)");
            self.graph.position(id).map(|i| i..i+1).unwrap_or(0..0)
        } else {0..self.graph.vertices.len()};
        let mut result=Results::default();
        let mut path=Vec::with_capacity(17);
        for depth in q.depth.clone().unwrap_or(n..=n) {
            for i in starts.clone() {
                path.clear();
                path.push(i);
                plan.walk(depth,&mut path,&mut result)?;
            }
        }
        result.finish(q,description)
    }
}
