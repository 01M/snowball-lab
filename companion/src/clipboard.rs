//! Read-only Win32 clipboard verification; the launcher owns staging.
use crate::template::Template;
use windows::{core::w,Win32::{
    Foundation::HGLOBAL,
    System::{DataExchange::{OpenClipboard,CloseClipboard,GetClipboardData,GetClipboardSequenceNumber,RegisterClipboardFormatW},
        Memory::{GlobalLock,GlobalUnlock,GlobalSize}},
}};
struct Clipboard;
impl Drop for Clipboard{fn drop(&mut self){unsafe{let _=CloseClipboard();}}}
unsafe fn bytes(format:u32)->Option<Vec<u8>>{
    let handle=GetClipboardData(format).ok()?;
    let global=HGLOBAL(handle.0);
    let len=GlobalSize(global);
    if len==0||len>8192{return None;}
    let ptr=GlobalLock(global);
    if ptr.is_null(){return None;}
    let data=std::slice::from_raw_parts(ptr.cast::<u8>(),len).to_vec();
    let _=GlobalUnlock(global);
    Some(data)
}
fn utf16(raw:&[u8])->Option<String>{
    if raw.len()%2!=0{return None;}
    let units:Vec<u16>=raw.chunks_exact(2).map(|p|u16::from_le_bytes([p[0],p[1]])).collect();
    let end=units.iter().position(|u|*u==0)?;
    if units[end..].iter().any(|u|*u!=0){return None;}
    String::from_utf16(&units[..end]).ok()
}
pub fn sequence()->u32{unsafe{GetClipboardSequenceNumber()}}
pub fn verify(template:&Template)->bool{
    unsafe{
        let hash=RegisterClipboardFormatW(w!("GPUI internal text hash"));
        let metadata=RegisterClipboardFormatW(w!("GPUI internal metadata"));
        if hash==0||metadata==0||OpenClipboard(None).is_err(){return false;}
        let _lock=Clipboard;
        let text=bytes(13).and_then(|b|utf16(&b));
        let meta=bytes(metadata).and_then(|b|utf16(&b));
        let opaque=bytes(hash);
        text.as_deref()==Some(template.text.as_str())&&meta.as_deref()==Some(template.metadata.as_str())
            &&opaque.is_some_and(|b|b.starts_with(&template.hash)&&b[8..].iter().all(|x|*x==0))
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn checks_utf16(){assert_eq!(utf16(&[65,0,0,0]),Some("A".into()));assert_eq!(utf16(&[65,0]),None);assert_eq!(utf16(&[65,0,0,0,66,0]),None);}
}
