//! Read-only Win32 clipboard verification; the launcher owns staging.
use crate::{template::Template, session_health::{ClipboardHealth, PayloadRead}};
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
fn observe_payload(template:&Template)->PayloadRead{
    unsafe{
        let hash=RegisterClipboardFormatW(w!("GPUI internal text hash"));
        let metadata=RegisterClipboardFormatW(w!("GPUI internal metadata"));
        if hash==0||metadata==0{return PayloadRead::Unavailable;}
        if OpenClipboard(None).is_err(){return PayloadRead::Busy;}
        let _lock=Clipboard;
        let text=bytes(13).and_then(|b|utf16(&b));
        let meta=bytes(metadata).and_then(|b|utf16(&b));
        let opaque=bytes(hash);
        let (Some(text),Some(meta),Some(opaque))=(text,meta,opaque)else{return PayloadRead::Unavailable;};
        if text==template.text&&meta==template.metadata
            &&opaque.starts_with(&template.hash)&&opaque[8..].iter().all(|x|*x==0){
            PayloadRead::Matches
        }else{PayloadRead::Mismatch}
    }
}
// The expected sequence belongs to the original caller. Never adopt a
// new sequence, modify the clipboard, or treat a failed read as verification.
pub fn observe_bound(template:&Template,expected:u32)->ClipboardHealth{
    crate::session_health::retry_bound_read(
        ||observe_bound_once(template,expected),
        ||std::thread::sleep(std::time::Duration::from_millis(50)),
    )
}
fn observe_bound_once(template:&Template,expected:u32)->ClipboardHealth{
    let before=sequence();
    if expected==0||before==0||before!=expected{
        return ClipboardHealth::classify(expected,before,PayloadRead::Unavailable,before);
    }
    let payload=observe_payload(template);
    ClipboardHealth::classify(expected,before,payload,sequence())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn checks_utf16(){assert_eq!(utf16(&[65,0,0,0]),Some("A".into()));assert_eq!(utf16(&[65,0]),None);assert_eq!(utf16(&[65,0,0,0,66,0]),None);}
}
