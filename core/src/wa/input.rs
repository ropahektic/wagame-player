//! A live game's input as Windows delivers it to WA: window messages to WA's window procedure
//! 0x572660 between frames (keys, mouse buttons, mouse movement), the key state behind
//! GetKeyState / GetKeyboardState (`Wa::keys`, host.rs), the cursor WA recentres.

use super::call::Regs;
use super::load::GI;
use super::{Gap, Wa};

impl Wa {
    /// A live game's window, active as WA makes it when it gets the focus (0x572620: the
    /// cursor captured, session +0x2C = 1, the keyboard polled); its window procedure
    /// subclassed (0x6B39BC), the rest to DefWindowProc
    pub fn activate_window(&mut self) -> Result<(), Gap> {
        self.m.w32(0x006B_39BC, 1);
        self.m.w32(0x006B_39C4, super::host::DEF_PROC);
        self.gen_call(0x0057_2620, Regs::default(), &[])?;
        Ok(())
    }

    /// A window message to WA's window procedure 0x572660 (stdcall hwnd, message, wParam,
    /// lParam), as Windows delivers it between frames: the keys (WM_KEYDOWN / WM_KEYUP set
    /// the keyboard's +0x11C state), the mouse buttons
    pub fn window_message(&mut self, msg: u32, wparam: u32, lparam: u32) -> Result<u32, Gap> {
        self.gen_call(0x0057_2660, Regs::default(), &[0, msg, wparam, lparam])
    }

    /// What WA's message pump does after each message (0x572ED0, headful, the window active):
    /// the cursor back to the session's centre (+0x54 / +0x58) when it left it, the position
    /// WM_MOUSEMOVE measures from (+0x80 / +0x84) with it
    pub fn recentre_cursor(&mut self) {
        let s = self.m.r32(0x007A_0884);
        if self.m.r32(GI + 0xF914) != 0 || self.m.r8(0x0088_E485) != 0 || self.m.r32(s + 0x2C) == 0 {
            return;
        }
        let (cx, cy) = (self.m.i32(s + 0x54), self.m.i32(s + 0x58));
        if (self.m.i32(s + 0x80), self.m.i32(s + 0x84)) != (cx, cy) {
            self.m.wi(s + 0x80, cx);
            self.m.wi(s + 0x84, cy);
            self.cursor = (cx, cy);
        }
    }

    /// A key or mouse button down / up (`vk`: the Windows virtual-key code; 1 / 2 / 4 the left /
    /// right / middle button): the key state Windows keeps, then the message WA's window gets
    pub fn key(&mut self, vk: u32, down: bool) -> Result<(), Gap> {
        if self.keys.len() != 0x100 {
            self.keys = vec![0; 0x100];
        }
        let vk = vk & 0xFF;
        let k = &mut self.keys[vk as usize];
        let repeat = down && *k & 0x80 != 0;
        if down {
            if *k & 0x80 == 0 {
                *k ^= 1;
            }
            *k |= 0x80;
        } else {
            *k &= !0x80;
        }
        let (x, y) = self.cursor;
        let pos = (x as u32 & 0xFFFF) | ((y as u32 & 0xFFFF) << 16);
        let scan = super::host::scan_code(vk) << 16;
        let (msg, wparam, lparam) = match (vk, down) {
            // WM_LBUTTONDOWN / UP, WM_RBUTTON.., WM_MBUTTON..; wParam the buttons held (MK_*)
            (1, d) => (if d { 0x201 } else { 0x202 }, d as u32, pos),
            (2, d) => (if d { 0x204 } else { 0x205 }, (d as u32) << 1, pos),
            (4, d) => (if d { 0x207 } else { 0x208 }, (d as u32) << 4, pos),
            // WM_KEYDOWN / WM_KEYUP: lParam the repeat count 1, the scan code, the previous
            // state, the transition
            (_, true) => (0x100, vk, 1 | scan | (repeat as u32) << 30),
            (_, false) => (0x101, vk, 1 | scan | 0xC000_0000),
        };
        self.window_message(msg, wparam, lparam)?;
        Ok(())
    }

    /// The mouse moved by (`dx`, `dy`): the cursor with it, WM_MOUSEMOVE there (wParam the
    /// buttons held), then the recentring WA's message pump does
    pub fn mouse_move(&mut self, dx: i32, dy: i32) -> Result<(), Gap> {
        self.cursor = (self.cursor.0 + dx, self.cursor.1 + dy);
        let (x, y) = self.cursor;
        let held = |vk: usize| self.keys.get(vk).is_some_and(|k| k & 0x80 != 0) as u32;
        let buttons = held(1) | held(2) << 1 | held(4) << 4;
        self.window_message(0x200, buttons, (x as u32 & 0xFFFF) | ((y as u32 & 0xFFFF) << 16))?;
        self.recentre_cursor();
        Ok(())
    }
}
