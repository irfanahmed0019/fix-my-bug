// A small, deliberately strict front end for pipelines of integer transforms.
// Every accepted expression is range checked before emitting signed i32 operations.
use std::{collections::HashMap,fmt::Write as _,fs,io::Write,path::Path,process::{Command,Stdio}};
fn number(s:&str)->Option<u32>{
    let n=s.parse::<u32>().ok()?;
    (n.to_string()==s && n<=i32::MAX as u32).then_some(n)
}
fn lower(text:&str,ext:&str,stem:&str)->Option<(String,Vec<u8>)>{
    let mut binary=Vec::new();
    let py=ext=="py";
    let mut lines=text.lines().filter(|x|!x.trim().is_empty()).peekable();
    let (signature,main,init,tail)=match ext {
        "java"=>{if !stem.starts_with(|c:char| c.is_ascii_uppercase()) || !stem.bytes().all(|c|c.is_ascii_alphanumeric()) || stem=="System" || stem=="String" || lines.next()? != format!("public class {stem} {{") {return None}
            ("static int ","public static void main(String[] args) {","int v = ",vec!["System.out.println(v);","}","}"])},
        "rs"=>("fn ","fn main() {","let mut v: i32 = ",vec!["println!(\"{}\", v);","}"]),
        "py"=>("def ","","v = ",vec!["print(v)"]),
        "c"|"cpp"=>{if lines.next()? != "#include <stdio.h>" {return None}
            ("int ","int main(void) {","int v = ",vec!["printf(\"%d\\n\", v);","return 0;","}"])},
        _=>return None
    };
    let semi=if py {""} else {";"};
    let mut code=String::from(".text\n.global _start\n");
    let mut funcs=HashMap::new();
    while if py {lines.peek()?.starts_with(signature)} else {*lines.peek()?!=main} {
        let name=lines.next()?.strip_prefix(signature)?.strip_suffix(match ext {
            "py"=>"(v):","rs"=>"(mut v: i32) -> i32 {",_=>"(int v) {"})?;
        if !name.starts_with(|c:char|c.is_ascii_lowercase()) || !name.bytes().all(|c|c.is_ascii_alphanumeric() || c==b'_') || !name.contains('_') && !name.ends_with(|c:char|c.is_ascii_digit()) {return None}
        let index=funcs.len();
        let start=binary.len();
        // Derive a sufficient input bound from the first operation.
        let mut input=i32::MAX as u32;
        let mut bound=None;
        loop{
            let line=lines.next()?.strip_prefix("    ")?.strip_suffix(semi)?;
            if line=="return v"{break}
            let (lhs,m)=line.strip_prefix("v = (v * ")?.split_once(") % ")?;
            let (a,b)=lhs.split_once(" + ")?;
            let (a,b,m)=(number(a)?,number(b)?,number(m)?);
            if m==0 || a==0 {return None}
            let max=(i32::MAX as u32-b)/a;
            if let Some(v)=bound {if v>max {return None}} else {input=max}
            bound=Some(m-1);
            // imul eax,eax,a; add eax,b; clear high half; div ecx; eax = remainder
            binary.extend([0x69,0xc0]);
            binary.extend(a.to_le_bytes());
            binary.push(0x05);
            binary.extend(b.to_le_bytes());
            binary.extend([0x31,0xd2,0xb9]);
            binary.extend(m.to_le_bytes());
            binary.extend([0xf7,0xf1,0x89,0xd0]);
        }
        if !py && lines.next()? != "}" {return None}
        if funcs.insert(name,(index,input,bound?,false)).is_some(){return None}
        binary.push(0xc3);
        writeln!(code,"f{index}:\n.incbin \"ops.bin\",{start},{}",binary.len()-start).ok()?;
    }
    if !py {lines.next()?;}
    let mut bound=number(lines.next()?.strip_prefix(init)?.strip_suffix(semi)?)?;
    writeln!(code,"_start:\nmov ${bound},%eax").ok()?;
    while lines.peek()?.starts_with("v = ") {
        let name=lines.next()?.strip_prefix("v = ")?.strip_suffix(semi)?.strip_suffix("(v)")?;
        let (id,max,out,used)=funcs.get_mut(name)?;
        if bound>*max {return None}
        *used=true;
        bound=*out;
        writeln!(code,"call f{id}").ok()?;
    }
    if funcs.values().any(|v|!v.3) || !lines.eq(tail){return None}
    code.push_str(include_str!("decimal.s"));
    Some((code,binary))
}
pub fn build(file:&str,out:&str)->Result<u8,()> {
    let source=Path::new(file);
    let (code,binary)=(||{
        if !cfg!(all(target_os="linux",target_arch="x86_64")) || fs::metadata(file).ok()?.len()>4000000{return None}
        let ext=source.extension()?.to_str()?;
        lower(&fs::read_to_string(file).ok()?,ext,source.file_stem()?.to_str()?)
    })().ok_or_else(||eprintln!("FMB ERROR  Unsupported native pipeline.\nSuggestion : Run fmb {file} without --native or use the full toolchain."))?;
    let tmp=std::env::temp_dir().canonicalize().map_err(|e|eprintln!("{e}"))?.join(format!("fmb-large-{}",std::process::id()));
    use std::os::unix::fs::{DirBuilderExt,OpenOptionsExt};
    fs::DirBuilder::new().mode(0o700).create(&tmp).map_err(|e|eprintln!("{e}"))?;
    let result=(||->std::io::Result<()>{
        let obj=tmp.join("a.o");
        let exe=tmp.join("app");
        fs::write(tmp.join("ops.bin"),binary)?;
        let mut child=Command::new("as").current_dir(&tmp).arg("-o").arg(&obj).stdin(Stdio::piped()).spawn()?;
        let write=child.stdin.take().unwrap().write_all(code.as_bytes());
        let status=child.wait()?;
        write?;
        if !status.success() || !Command::new("ld").arg("-o").arg(&exe).arg(obj).status()?.success(){return Err(std::io::Error::other("assembly failed"))}
        let mut dest=fs::OpenOptions::new().write(true).create_new(true).mode(0o755).open(out)?;
        if let Err(e)=dest.write_all(&fs::read(exe)?){let _=fs::remove_file(out);return Err(e)}
        Ok(())
    })();
    let _=fs::remove_dir_all(tmp);
    result.map(|_|0).map_err(|e|eprintln!("FMB ERROR  {e}\nSuggestion : Use a new output path and install binutils."))
}
