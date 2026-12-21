const SIZE: usize = 4096;
static mut INPUT: [u8; SIZE] = [0; SIZE];

fn accepts(needle:&str, row:&str, selected:u32, marks:u32, license:u32, only:u32)->bool {
 if selected != 0 && marks & selected == 0 {return false}
 if only != 0 && license != only {return false}
 let hay=row.to_lowercase();
 needle.to_lowercase().split_whitespace().all(|term| hay.contains(term))
}
#[unsafe(no_mangle)]
pub extern "C" fn search_buffer()->*mut u8{std::ptr::addr_of_mut!(INPUT).cast::<u8>()}
#[unsafe(no_mangle)]
pub extern "C" fn search_accept(q:u32, len:u32,selected:u32,marks:u32,license:u32,only:u32)->u32{
 let q=q as usize;let len=len as usize;
 let Some(total)=q.checked_add(len).filter(|&x|x<=SIZE) else{return 0};
 // One synchronous caller writes only to the exported fixed-size buffer.
 let bytes=unsafe{std::slice::from_raw_parts(search_buffer(),total)};
 let (Ok(needle),Ok(row))=(std::str::from_utf8(&bytes[..q]),std::str::from_utf8(&bytes[q..])) else{return 0};
 u32::from(accepts(needle,row,selected,marks,license,only))
}
#[unsafe(no_mangle)]
pub extern "C" fn search_cmp(a:i32,b:i32)->i32{b.cmp(&a) as i32}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn matches_project_words(){assert!(accepts("RUST ocr","rusty OCR utilities",0,4,1,0));assert!(!accepts("rust spreadsheet","rusty OCR utilities",0,4,1,0))}
 #[test]fn matches_selected_evidence(){assert!(accepts("","example",4,5,1,1));assert!(!accepts("","example",2,5,1,1));assert!(!accepts("","example",4,5,1,2))}
 #[test]fn orders_missing_after_known(){assert_eq!(search_cmp(i32::MIN,-8),1);assert_eq!(search_cmp(9,2),-1);}
 #[test]fn bounds_are_enforced(){assert_eq!(search_accept(4096,400,0,0,0,0),0);}
}
