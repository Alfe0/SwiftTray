//! Windows SYSTEM theme for taskbar icons (not the app window color).
//! HKCU SystemUsesLightTheme follows the user's light/dark taskbar choice.
use crate::native::wide;
use std::ptr;

#[link(name="advapi32")]
extern "system" {
    fn RegOpenKeyExW(root:isize,subkey:*const u16,options:u32,access:u32,result:*mut isize)->i32;
    fn RegQueryValueExW(key:isize,name:*const u16,reserved:*mut u32,
        data_type:*mut u32,data:*mut u8,data_len:*mut u32)->i32;
    fn RegCloseKey(key:isize)->i32;
}

pub fn system_uses_light_theme()->bool {
    const HKEY_CURRENT_USER:isize=0x8000_0001u32 as i32 as isize;
    const KEY_QUERY_VALUE:u32=1;
    const REG_DWORD:u32=4;
    let path=wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let name=wide("SystemUsesLightTheme");
    let mut key=0isize;
    let status=unsafe {RegOpenKeyExW(HKEY_CURRENT_USER,path.as_ptr(),0,KEY_QUERY_VALUE,&mut key)};
    if status!=0 {return false;} // dark is the safe fallback
    let mut value=0u32;
    let mut ty=0u32;
    let mut size=4u32;
    let result=unsafe {RegQueryValueExW(key,name.as_ptr(),ptr::null_mut(),&mut ty,
        &mut value as *mut u32 as *mut u8,&mut size)};
    unsafe {RegCloseKey(key);}
    result==0 && ty==REG_DWORD && size==4 && value!=0
}
