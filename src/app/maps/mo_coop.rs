//! MO 3.3 client missions. Keep the publisher's MultiMaps order on every peer.
use std::{collections::BTreeMap,path::Path};

#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Mission {
    pub token:String,
    pub title:String,
    pub briefing:String,
    pub side:u8,
    pub colors:[u8;2],
    pub enemies:Vec<[u8;3]>,
    pub credits:Option<i32>,
}
pub fn read(root:&Path)->Vec<Mission>{
    let Ok(text)=std::fs::read_to_string(root.join("INI/MentalOmegaMaps.ini")) else{return vec![]};
    parse(&text).into_iter().filter(|m|root.join(format!("{}.map",m.token)).is_file()).collect()
}
fn parse(text:&str)->Vec<Mission>{
    let mut order=Vec::new();
    let mut sections=BTreeMap::<&str,BTreeMap<&str,&str>>::new();
    let mut section="";
    for raw in text.trim_start_matches('\u{feff}').lines(){
        let line=raw.split(';').next().unwrap_or("").trim();
        if let Some(name)=line.strip_prefix('[').and_then(|s|s.strip_suffix(']')){
            section=name;
        } else if let Some((k,v))=line.split_once('='){
            if section=="MultiMaps" && k.trim().starts_with("COOP-"){order.push(v.trim());}
            if section.starts_with(r"MapsMO\Cooperative\coop_"){
                sections.entry(section).or_default().insert(k.trim(),v.trim());
            }
        }
    }
    order.into_iter().filter_map(|name|{
        let id=name.strip_prefix(r"MapsMO\Cooperative\coop_")?;
        if id.is_empty() || !id.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'){return None;}
        let fields=sections.get(name)?;
        let get=|k|fields.get(k).copied();
        if !get("IsCoopMission")?.eq_ignore_ascii_case("true") || get("MinPlayers")?!="2" || get("MaxPlayers")?!="2"{return None;}
        let nums=|s:&str|s.split(',').map(|n|n.trim().parse::<u8>().ok()).collect::<Option<Vec<_>>>();
        let excluded=nums(get("DisallowedPlayerSides")?)?;
        let [side]:[u8;1]=(0..12).filter(|n|!excluded.contains(n)).collect::<Vec<_>>().try_into().ok()?;
        let excluded=nums(get("DisallowedPlayerColors")?)?;
        let colors=(0..13).filter(|n|!excluded.contains(n)).collect::<Vec<_>>().try_into().ok()?;
        let mut enemies=Vec::new();
        for key in ["EnemyHouse0","EnemyHouse1","EnemyHouse2"]{
            if let Some(v)=get(key){
                let row:[u8;3]=nums(v)?.try_into().ok()?;
                if row[0]>=12 || row[1]>=13 || row[2] as usize!=enemies.len()+2{return None;}
                enemies.push(row);
            }
        }
        if enemies.len()<2{return None;}
        Some(Mission{token:name.replace('\\',"/"),title:get("Description")?.to_owned(),briefing:get("Briefing").unwrap_or("").replace('@',"\n"),side,colors,enemies,credits:get("Credits").and_then(|s|s.parse().ok())})
    }).collect()
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn installed_catalog(){
        let Some(root)=std::env::var_os("MO_TEST_ROOT") else{return};
        let missions=read(Path::new(&root));
        for m in &missions{println!("{} {} {:?}",m.token,m.title,m.colors);}
        assert_eq!(missions.len(),36);
        assert_eq!(missions[0].title,"盟军：流浪车手");
        assert_eq!(missions[0].enemies,[[4,1,2],[4,7,3]]);
        assert_eq!(missions.iter().filter(|m|m.enemies.len()==3).count(),2);
        assert_eq!(missions.iter().map(|m|&m.token).collect::<std::collections::BTreeSet<_>>().len(),36);
    }
}
