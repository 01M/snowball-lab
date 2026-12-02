//! Validates only the exact copied Phoenix throw-template shape.
//! The hash is opaque: no synthesis, modification or claim of authenticity.
#[derive(Debug,Clone)]
pub struct Template {
    pub text:String,
    pub hash:[u8;8],
    pub metadata:String,
}
impl Template {
    pub fn parse(text:String,hash:&str,metadata:String)->Result<Self,&'static str>{
        let target=text.strip_prefix("/throw target:@").ok_or("not a copied throw template")?;
        if target.trim().is_empty()||target.trim()!=target||target.chars().any(|c|c.is_control())
            ||target.contains(['<','>','@'])||text.encode_utf16().count()>256{return Err("invalid template display text");}
        let id=metadata.strip_prefix("mana-rich-text:/throw target:<@").and_then(|s|s.strip_suffix('>'))
            .ok_or("unexpected GPUI metadata")?;
        if !(17..=20).contains(&id.len())||!id.bytes().all(|b|b.is_ascii_digit())
            ||id.parse::<u64>().ok().filter(|n|*n>0).is_none(){return Err("invalid mention ID");}
        if hash.len()!=16||!hash.bytes().all(|b|b.is_ascii_hexdigit()){return Err("invalid GPUI hash length or encoding");}
        let mut bytes=[0u8;8];
        for (i,b) in bytes.iter_mut().enumerate(){*b=u8::from_str_radix(&hash[i*2..i*2+2],16).map_err(|_|"invalid GPUI hash")?;}
        Ok(Self{text,hash:bytes,metadata})
    }
    pub fn from_env()->Result<Self,Box<dyn std::error::Error>>{
        Ok(Self::parse(std::env::var("SNOWBALL_TEMPLATE_TEXT")?,&std::env::var("SNOWBALL_TEMPLATE_HASH")?,
            std::env::var("SNOWBALL_TEMPLATE_METADATA")?)?)
    }
    pub fn matches_display(&self,draft:&str,own:&str,display:&str)->bool{
        // A guild nickname may differ from the copied username. Only an
        // explicitly confirmed display label or original copied label is accepted.
        crate::plan::target_matches(draft,own,display)
            || crate::plan::target_matches(draft,own,self.text.strip_prefix("/throw target:@").unwrap_or(""))
    }
}
// Distinguish the three independent guards. An unknown list is not
// automatically harmless; keep the existing conservative submit policy.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DraftReadiness {
    Empty,
    TargetMismatch,
    SlashSuggestions,
    ArgumentLists,
    Ready,
}
impl DraftReadiness {
    pub fn reason(self)->&'static str{
        match self{
            Self::Empty=>"restored composer still empty",
            Self::TargetMismatch=>"restored draft does not match approved target or copied label",
            Self::SlashSuggestions=>"slash suggestions still reported by UIA",
            Self::ArgumentLists=>"argument selection lists still reported by UIA",
            Self::Ready=>"restored draft verified",
        }
    }
}
pub fn draft_readiness(template:&Template,s:&crate::model::Snapshot,own:&str,target:&str)->DraftReadiness{
    if s.value.is_empty(){DraftReadiness::Empty}
    else if !template.matches_display(&s.value,own,target){DraftReadiness::TargetMismatch}
    else if !s.suggestions.is_empty(){DraftReadiness::SlashSuggestions}
    else if !s.argument_lists.is_empty(){DraftReadiness::ArgumentLists}
    else{DraftReadiness::Ready}
}

#[cfg(test)]
mod tests{
    use super::*;
    const META:&str="mana-rich-text:/throw target:<@123456789012345678>";
    #[test]fn validates_opaque_template(){
        let t=Template::parse("/throw target:@peer".into(),"0123456789abcdef",META.into()).unwrap();
        assert_eq!(t.hash,[1,35,69,103,137,171,205,239]);
        assert!(t.matches_display("/throw target:@Peer","Self","Peer"));
        assert!(t.matches_display("/throw target:@Nickname","Self","Nickname"));
        assert!(!t.matches_display("/throw target:@Self","Self","Self"));
        assert!(!t.matches_display("/throw target:@Other","Self","Nickname"));
    }
    #[test]fn draft_readiness_distinguishes_blockers(){
        use crate::model::{Snapshot,Suggestion,ArgumentList};
        let t=Template::parse("/throw target:@peer".into(),"0123456789abcdef",META.into()).unwrap();
        let mut s=Snapshot{composer_name:"test".into(),focused:true,read_only:false,
            value:String::new(),document:None,suggestions:vec![],argument_lists:vec![]};
        let check=|s:&Snapshot|draft_readiness(&t,s,"Self","Nickname");
        assert_eq!(check(&s),DraftReadiness::Empty);
        s.value="/throw target:@Other".into();
        assert_eq!(check(&s),DraftReadiness::TargetMismatch);
        s.value="/throw target:@Nickname".into();
        assert_eq!(check(&s),DraftReadiness::Ready);
        s.suggestions.push(Suggestion{name:"/throw Snowball Bot".into(),selected:true,container:None});
        assert_eq!(check(&s),DraftReadiness::SlashSuggestions);
        s.suggestions.clear();
        s.argument_lists.push(ArgumentList{container:"unknown".into(),visible_items:1,selected_items:0});
        assert_eq!(check(&s),DraftReadiness::ArgumentLists);
        s.argument_lists.clear();
        assert_eq!(check(&s),DraftReadiness::Ready);
        s.value="/throw target:@Self".into();
        assert_eq!(check(&s),DraftReadiness::TargetMismatch);
    }
    #[test]fn rejects_malformed_templates(){
        for text in ["/collect ","/throw target:@","/throw target:@a\n/collect","/throw target:@<@id>","/throw target:@a@b"]{
            assert!(Template::parse(text.into(),"0123456789abcdef",META.into()).is_err());
        }
        for metadata in ["mana-rich-text:/throw target:<@1>","mana-rich-text:/throw target:<@123456789012345678> more","mana-rich-text:/collect ","mana-rich-text:/throw target:<@99999999999999999999>"]{
            assert!(Template::parse("/throw target:@peer".into(),"0123456789abcdef",metadata.into()).is_err());
        }
        assert!(Template::parse("/throw target:@peer".into(),"invalid",META.into()).is_err());
    }
}
