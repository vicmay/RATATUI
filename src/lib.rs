use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::ptr;
use std::sync::Mutex;
use std::collections::HashMap;
use tcl_sys::*;
use ratatui::prelude::*;
use ratatui::widgets::*;
use ratatui::widgets::calendar::{Monthly, CalendarEventStore};
use ratatui::widgets::canvas::{self, Canvas};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent, MouseEventKind, MouseButton, EnableMouseCapture, DisableMouseCapture};
use crossterm::event::read as read_event;
use std::io::{self, stdout, Write};
use std::time::Duration;
#[cfg(unix)]
use std::os::unix::io::AsRawFd;
use time::{Date, Month, OffsetDateTime};

lazy_static::lazy_static! {
    static ref TERMINAL: Mutex<Option<Terminal<CrosstermBackend<io::Stdout>>>> = Mutex::new(None);
    static ref STYLES: Mutex<HashMap<String, Style>> = Mutex::new(HashMap::new());
    static ref WIDGET_STATES: Mutex<HashMap<String, WidgetState>> = Mutex::new(HashMap::new());
    static ref CANVAS_STATES: Mutex<HashMap<String, CanvasState>> = Mutex::new(HashMap::new());
}

// Canvas state storage
#[derive(Clone)]
struct CanvasState {
    x_bounds: [f64; 2],
    y_bounds: [f64; 2],
    shapes: Vec<CanvasShape>,
}

#[derive(Clone)]
enum CanvasShape {
    Line { x1: f64, y1: f64, x2: f64, y2: f64, color: Color },
    Rectangle { x: f64, y: f64, width: f64, height: f64, color: Color },
    Circle { x: f64, y: f64, radius: f64, color: Color },
    Points { points: Vec<(f64, f64)>, color: Color },
}

// Widget state storage
#[derive(Clone)]
enum WidgetState {
    List { selected: Option<usize> },
    Table { selected: Option<usize>, offset: usize },
}

// Helper function to properly extract UTF-8 strings from TCL objects
// TCL uses modified UTF-8 (CESU-8) internally, so we need to convert from Unicode
unsafe fn tcl_obj_to_string(obj: *mut Tcl_Obj) -> String {
    let mut length: c_int = 0;
    let unicode_ptr = Tcl_GetUnicodeFromObj(obj, &mut length as *mut c_int);
    
    if unicode_ptr.is_null() || length == 0 {
        return String::new();
    }
    
    // TCL's Tcl_UniChar is typically u16 (UTF-16)
    // Create a slice of u16 values
    let unicode_slice = std::slice::from_raw_parts(unicode_ptr as *const u16, length as usize);
    
    // Convert UTF-16 to String
    String::from_utf16_lossy(unicode_slice)
}

#[no_mangle]
pub extern "C" fn Ratatuitcl_Init(interp: *mut Tcl_Interp) -> c_int {
    unsafe {
        let version_str = CString::new("8.6").unwrap();
        if Tcl_InitStubs(interp, version_str.as_ptr(), 0) == ptr::null_mut() {
            return TCL_ERROR as c_int;
        }
        
        let pkg_name = CString::new("ratatui").unwrap();
        let pkg_version = CString::new("0.1.0").unwrap();
        if Tcl_PkgProvide(interp, pkg_name.as_ptr(), pkg_version.as_ptr()) == TCL_ERROR as c_int {
            return TCL_ERROR as c_int;
        }
        
        register_commands(interp);
        
        TCL_OK as c_int
    }
}

unsafe fn register_commands(interp: *mut Tcl_Interp) {
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::init\0".as_ptr() as *const c_char,
        Some(init_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::cleanup\0".as_ptr() as *const c_char,
        Some(cleanup_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::draw\0".as_ptr() as *const c_char,
        Some(draw_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::render\0".as_ptr() as *const c_char,
        Some(render_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::list\0".as_ptr() as *const c_char,
        Some(list_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::table\0".as_ptr() as *const c_char,
        Some(table_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::gauge\0".as_ptr() as *const c_char,
        Some(gauge_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::linegauge\0".as_ptr() as *const c_char,
        Some(linegauge_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::barchart\0".as_ptr() as *const c_char,
        Some(barchart_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::sparkline\0".as_ptr() as *const c_char,
        Some(sparkline_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::tabs\0".as_ptr() as *const c_char,
        Some(tabs_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::clear\0".as_ptr() as *const c_char,
        Some(clear_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::scrollbar\0".as_ptr() as *const c_char,
        Some(scrollbar_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::layout\0".as_ptr() as *const c_char,
        Some(layout_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::paragraph\0".as_ptr() as *const c_char,
        Some(paragraph_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::block\0".as_ptr() as *const c_char,
        Some(block_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::read_key\0".as_ptr() as *const c_char,
        Some(read_key_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::poll_key\0".as_ptr() as *const c_char,
        Some(poll_key_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::wait_key\0".as_ptr() as *const c_char,
        Some(wait_key_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::poll_mouse\0".as_ptr() as *const c_char,
        Some(poll_mouse_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::poll_event\0".as_ptr() as *const c_char,
        Some(poll_event_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::wait_event\0".as_ptr() as *const c_char,
        Some(wait_event_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::chart\0".as_ptr() as *const c_char,
        Some(chart_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::calendar\0".as_ptr() as *const c_char,
        Some(calendar_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::style::create\0".as_ptr() as *const c_char,
        Some(style_create_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::style::get\0".as_ptr() as *const c_char,
        Some(style_get_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::list::state::create\0".as_ptr() as *const c_char,
        Some(list_state_create_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::list::state::select\0".as_ptr() as *const c_char,
        Some(list_state_select_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::list::stateful\0".as_ptr() as *const c_char,
        Some(list_stateful_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::table::state::create\0".as_ptr() as *const c_char,
        Some(table_state_create_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::table::state::select\0".as_ptr() as *const c_char,
        Some(table_state_select_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::table::stateful\0".as_ptr() as *const c_char,
        Some(table_stateful_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::canvas::create\0".as_ptr() as *const c_char,
        Some(canvas_create_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::canvas::line\0".as_ptr() as *const c_char,
        Some(canvas_line_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::canvas::rectangle\0".as_ptr() as *const c_char,
        Some(canvas_rectangle_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::canvas::circle\0".as_ptr() as *const c_char,
        Some(canvas_circle_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::canvas::points\0".as_ptr() as *const c_char,
        Some(canvas_points_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::canvas::clear\0".as_ptr() as *const c_char,
        Some(canvas_clear_cmd),
        ptr::null_mut(),
        None,
    );
    
    Tcl_CreateObjCommand(
        interp,
        b"ratatui::canvas::render\0".as_ptr() as *const c_char,
        Some(canvas_render_cmd),
        ptr::null_mut(),
        None,
    );
}

extern "C" fn init_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    _objc: c_int,
    _objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        // CRITICAL: Flush stdin's buffer BEFORE entering raw mode
        // This clears any garbage data from TCL or shell
        // Note: Only available on Unix platforms
        #[cfg(unix)]
        {
            let stdin_fd = io::stdin().as_raw_fd();
            libc::tcflush(stdin_fd, libc::TCIFLUSH);
        }
        
        // Enter alternate screen FIRST, before raw mode
        if execute!(stdout(), EnterAlternateScreen).is_err() {
            set_tcl_result_string(interp, "Failed to enter alternate screen");
            return TCL_ERROR as c_int;
        }
        stdout().flush().ok();
        
        // Small delay for alternate screen to take effect
        std::thread::sleep(Duration::from_millis(50));
        
        // NOW enable raw mode
        if enable_raw_mode().is_err() {
            set_tcl_result_string(interp, "Failed to enable raw mode");
            execute!(stdout(), LeaveAlternateScreen).ok();
            return TCL_ERROR as c_int;
        }
        
        // Enable mouse capture
        if execute!(stdout(), EnableMouseCapture).is_err() {
            set_tcl_result_string(interp, "Failed to enable mouse capture");
            disable_raw_mode().ok();
            execute!(stdout(), LeaveAlternateScreen).ok();
            return TCL_ERROR as c_int;
        }
        
        // Flush stdin again after entering raw mode
        #[cfg(unix)]
        {
            let stdin_fd = io::stdin().as_raw_fd();
            libc::tcflush(stdin_fd, libc::TCIFLUSH);
        }
        
        // Give everything time to stabilize
        std::thread::sleep(Duration::from_millis(200));
        
        // Drain any crossterm events
        while event::poll(Duration::from_millis(50)).unwrap_or(false) {
            let _ = read_event();
        }
        
        // Final flush to be absolutely sure
        #[cfg(unix)]
        {
            let stdin_fd = io::stdin().as_raw_fd();
            libc::tcflush(stdin_fd, libc::TCIFLUSH);
        }
        
        let backend = CrosstermBackend::new(stdout());
        match Terminal::new(backend) {
            Ok(term) => {
                let mut terminal_guard = TERMINAL.lock().unwrap();
                *terminal_guard = Some(term);
            }
            Err(e) => {
                set_tcl_result_string(interp, &format!("Failed to create terminal: {}", e));
                disable_raw_mode().ok();
                execute!(stdout(), LeaveAlternateScreen).ok();
                return TCL_ERROR as c_int;
            }
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn cleanup_cmd(
    _client_data: *mut std::ffi::c_void,
    _interp: *mut Tcl_Interp,
    _objc: c_int,
    _objv: *const *mut Tcl_Obj,
) -> c_int {
    let mut terminal_guard = TERMINAL.lock().unwrap();
    if terminal_guard.is_some() {
        *terminal_guard = None;
        execute!(stdout(), DisableMouseCapture, LeaveAlternateScreen).ok();
        disable_raw_mode().ok();
        stdout().flush().ok();
    }
    TCL_OK as c_int
}

extern "C" fn draw_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::draw text\"");
            return TCL_ERROR as c_int;
        }
        
        let text_obj = *objv.offset(1);
        let text = tcl_obj_to_string(text_obj);
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                let paragraph = Paragraph::new(text.as_str())
                    .block(Block::default().borders(Borders::ALL))
                    .wrap(Wrap { trim: true });
                f.render_widget(paragraph, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to draw to terminal");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn render_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        let title = if objc >= 2 {
            let title_obj = *objv.offset(1);
            let title_ptr = Tcl_GetString(title_obj);
            let title_cstr = CStr::from_ptr(title_ptr);
            title_cstr.to_string_lossy().to_string()
        } else {
            "Ratatui TCL".to_string()
        };
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                let block = Block::default()
                    .borders(Borders::ALL)
                    .title(title.as_str())
                    .title_alignment(Alignment::Center);
                f.render_widget(block, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render to terminal");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn list_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::list items ?title?\"");
            return TCL_ERROR as c_int;
        }
        
        let items_obj = *objv.offset(1);
        let mut item_count: c_int = 0;
        let mut items_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
        
        if Tcl_ListObjGetElements(interp, items_obj, &mut item_count, &mut items_ptr) == TCL_ERROR as c_int {
            set_tcl_result_string(interp, "Invalid list format");
            return TCL_ERROR as c_int;
        }
        
        let mut items: Vec<String> = Vec::new();
        for i in 0..item_count {
            let item_obj = *items_ptr.offset(i as isize);
            items.push(tcl_obj_to_string(item_obj));
        }
        
        let title = if objc >= 3 {
            let title_obj = *objv.offset(2);
            tcl_obj_to_string(title_obj)
        } else {
            "List".to_string()
        };
        
        let list_items: Vec<ListItem> = items.iter().map(|s| ListItem::new(s.as_str())).collect();
        let list = List::new(list_items)
            .block(Block::default().borders(Borders::ALL).title(title.as_str()))
            .highlight_style(Style::default().add_modifier(Modifier::BOLD));
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(list, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render list");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn table_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::table rows ?title?\"");
            return TCL_ERROR as c_int;
        }
        
        let rows_obj = *objv.offset(1);
        let mut row_count: c_int = 0;
        let mut rows_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
        
        if Tcl_ListObjGetElements(interp, rows_obj, &mut row_count, &mut rows_ptr) == TCL_ERROR as c_int {
            set_tcl_result_string(interp, "Invalid rows list format");
            return TCL_ERROR as c_int;
        }
        
        let mut table_rows: Vec<Row> = Vec::new();
        let mut first_row_cell_count: usize = 0;
        let mut all_cell_strings: Vec<Vec<String>> = Vec::new();
        
        for i in 0..row_count {
            let row_obj = *rows_ptr.offset(i as isize);
            let mut cell_count: c_int = 0;
            let mut cells_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
            
            if Tcl_ListObjGetElements(interp, row_obj, &mut cell_count, &mut cells_ptr) == TCL_ERROR as c_int {
                set_tcl_result_string(interp, &format!("Invalid row {} format", i));
                return TCL_ERROR as c_int;
            }
            
            if i == 0 {
                first_row_cell_count = cell_count as usize;
            }
            
            let mut row_strings: Vec<String> = Vec::new();
            for j in 0..cell_count {
                let cell_obj = *cells_ptr.offset(j as isize);
                row_strings.push(tcl_obj_to_string(cell_obj));
            }
            all_cell_strings.push(row_strings);
        }
        
        for row_strings in &all_cell_strings {
            let cells: Vec<Cell> = row_strings.iter().map(|s| Cell::from(s.as_str())).collect();
            table_rows.push(Row::new(cells));
        }
        
        let title = if objc >= 3 {
            let title_obj = *objv.offset(2);
            let title_ptr = Tcl_GetString(title_obj);
            let title_cstr = CStr::from_ptr(title_ptr);
            title_cstr.to_string_lossy().to_string()
        } else {
            "Table".to_string()
        };
        
        let widths = if first_row_cell_count == 0 {
            vec![]
        } else {
            vec![Constraint::Percentage(100 / first_row_cell_count as u16); first_row_cell_count]
        };
        
        let header = if first_row_cell_count > 0 {
            let header_cells: Vec<Cell> = (0..first_row_cell_count)
                .map(|i| Cell::from(format!("Column {}", i + 1)))
                .collect();
            Some(Row::new(header_cells).style(Style::default().add_modifier(Modifier::BOLD)))
        } else {
            None
        };
        
        let mut table = Table::new(table_rows, widths)
            .block(Block::default().borders(Borders::ALL).title(title.as_str()));
        if let Some(h) = header {
            table = table.header(h);
        }
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(table, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render table");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn gauge_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 3 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::gauge ratio label\"");
            return TCL_ERROR as c_int;
        }
        
        let ratio_obj = *objv.offset(1);
        let ratio_ptr = Tcl_GetString(ratio_obj);
        let ratio_str = CStr::from_ptr(ratio_ptr).to_string_lossy();
        let ratio: f64 = match ratio_str.parse::<f64>() {
            Ok(r) => r.max(0.0).min(1.0),
            Err(_) => {
                set_tcl_result_string(interp, "Invalid ratio value (must be 0.0-1.0)");
                return TCL_ERROR as c_int;
            }
        };
        
        let label_obj = *objv.offset(2);
        let label_ptr = Tcl_GetString(label_obj);
        let label_cstr = CStr::from_ptr(label_ptr);
        let label = label_cstr.to_string_lossy().to_string();
        
        let gauge = Gauge::default()
            .block(Block::default().borders(Borders::ALL).title("Progress"))
            .gauge_style(Style::default().fg(Color::Green))
            .percent((ratio * 100.0) as u16)
            .label(label.as_str());
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(gauge, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render gauge");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn linegauge_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 3 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::linegauge ratio label ?title?\"");
            return TCL_ERROR as c_int;
        }
        
        let ratio_obj = *objv.offset(1);
        let ratio_ptr = Tcl_GetString(ratio_obj);
        let ratio_str = CStr::from_ptr(ratio_ptr).to_string_lossy();
        let ratio: f64 = match ratio_str.parse::<f64>() {
            Ok(r) => r.max(0.0).min(1.0),
            Err(_) => {
                set_tcl_result_string(interp, "Invalid ratio value (must be 0.0-1.0)");
                return TCL_ERROR as c_int;
            }
        };
        
        let label_obj = *objv.offset(2);
        let label_ptr = Tcl_GetString(label_obj);
        let label_cstr = CStr::from_ptr(label_ptr);
        let label = label_cstr.to_string_lossy().to_string();
        
        let title = if objc >= 4 {
            let title_obj = *objv.offset(3);
            let title_ptr = Tcl_GetString(title_obj);
            let title_cstr = CStr::from_ptr(title_ptr);
            Some(title_cstr.to_string_lossy().to_string())
        } else {
            None
        };
        
        let mut linegauge = LineGauge::default()
            .filled_style(Style::default().fg(Color::Green))
            .ratio(ratio)
            .label(label.as_str());
        
        if let Some(ref t) = title {
            linegauge = linegauge.block(Block::default().borders(Borders::ALL).title(t.as_str()));
        }
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(linegauge, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render line gauge");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn barchart_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::barchart data ?title?\"");
            return TCL_ERROR as c_int;
        }
        
        let data_obj = *objv.offset(1);
        let mut item_count: c_int = 0;
        let mut items_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
        
        if Tcl_ListObjGetElements(interp, data_obj, &mut item_count, &mut items_ptr) == TCL_ERROR as c_int {
            set_tcl_result_string(interp, "Invalid data list format");
            return TCL_ERROR as c_int;
        }
        
        let mut bar_data: Vec<(String, u64)> = Vec::new();
        
        for i in 0..item_count {
            let item_obj = *items_ptr.offset(i as isize);
            let mut pair_count: c_int = 0;
            let mut pair_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
            
            if Tcl_ListObjGetElements(interp, item_obj, &mut pair_count, &mut pair_ptr) != TCL_OK as c_int || pair_count != 2 {
                set_tcl_result_string(interp, &format!("Invalid bar data format at index {}", i));
                return TCL_ERROR as c_int;
            }
            
            let label_obj = *pair_ptr.offset(0);
            let label_ptr = Tcl_GetString(label_obj);
            let label = CStr::from_ptr(label_ptr).to_string_lossy().to_string();
            
            let value_obj = *pair_ptr.offset(1);
            let value_ptr = Tcl_GetString(value_obj);
            let value_str = CStr::from_ptr(value_ptr).to_string_lossy();
            let value: u64 = match value_str.parse() {
                Ok(v) => v,
                Err(_) => {
                    set_tcl_result_string(interp, &format!("Invalid value at index {}", i));
                    return TCL_ERROR as c_int;
                }
            };
            
            bar_data.push((label, value));
        }
        
        let bars: Vec<Bar> = bar_data.iter()
            .map(|(label, value)| Bar::default().value(*value).label(label.as_str().into()))
            .collect();
        
        let title = if objc >= 3 {
            let title_obj = *objv.offset(2);
            let title_ptr = Tcl_GetString(title_obj);
            let title_cstr = CStr::from_ptr(title_ptr);
            title_cstr.to_string_lossy().to_string()
        } else {
            "Bar Chart".to_string()
        };
        
        let barchart = BarChart::default()
            .block(Block::default().borders(Borders::ALL).title(title.as_str()))
            .data(BarGroup::default().bars(&bars))
            .bar_width(3)
            .bar_gap(1);
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(barchart, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render bar chart");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn sparkline_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::sparkline data ?title?\"");
            return TCL_ERROR as c_int;
        }
        
        let data_obj = *objv.offset(1);
        let mut item_count: c_int = 0;
        let mut items_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
        
        if Tcl_ListObjGetElements(interp, data_obj, &mut item_count, &mut items_ptr) == TCL_ERROR as c_int {
            set_tcl_result_string(interp, "Invalid data list format");
            return TCL_ERROR as c_int;
        }
        
        let mut data: Vec<u64> = Vec::new();
        for i in 0..item_count {
            let item_obj = *items_ptr.offset(i as isize);
            let item_ptr = Tcl_GetString(item_obj);
            let item_str = CStr::from_ptr(item_ptr).to_string_lossy();
            match item_str.parse::<u64>() {
                Ok(v) => data.push(v),
                Err(_) => {
                    set_tcl_result_string(interp, &format!("Invalid value at index {}", i));
                    return TCL_ERROR as c_int;
                }
            }
        }
        
        let title = if objc >= 3 {
            let title_obj = *objv.offset(2);
            let title_ptr = Tcl_GetString(title_obj);
            let title_cstr = CStr::from_ptr(title_ptr);
            title_cstr.to_string_lossy().to_string()
        } else {
            "Sparkline".to_string()
        };
        
        let sparkline = Sparkline::default()
            .block(Block::default().borders(Borders::ALL).title(title.as_str()))
            .data(&data)
            .style(Style::default().fg(Color::Green));
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(sparkline, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render sparkline");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn chart_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::chart datasets ?title?\"");
            return TCL_ERROR as c_int;
        }
        
        // Parse datasets: list of {name data_points}
        // data_points is a list of {x y} pairs
        let datasets_obj = *objv.offset(1);
        let mut dataset_count: c_int = 0;
        let mut datasets_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
        
        if Tcl_ListObjGetElements(interp, datasets_obj, &mut dataset_count, &mut datasets_ptr) == TCL_ERROR as c_int {
            set_tcl_result_string(interp, "Invalid datasets list format");
            return TCL_ERROR as c_int;
        }
        
        let mut all_datasets: Vec<Dataset> = Vec::new();
        let mut all_data_storage: Vec<Vec<(f64, f64)>> = Vec::new();
        
        for i in 0..dataset_count {
            let dataset_obj = *datasets_ptr.offset(i as isize);
            let mut parts_count: c_int = 0;
            let mut parts_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
            
            if Tcl_ListObjGetElements(interp, dataset_obj, &mut parts_count, &mut parts_ptr) != TCL_OK as c_int || parts_count < 2 {
                set_tcl_result_string(interp, &format!("Invalid dataset format at index {}", i));
                return TCL_ERROR as c_int;
            }
            
            // Get dataset name (currently unused, but kept for future use)
            let _name_obj = *parts_ptr.offset(0);
            let _name_ptr = Tcl_GetString(_name_obj);
            let _name = CStr::from_ptr(_name_ptr).to_string_lossy().to_string();
            
            // Get data points
            let points_obj = *parts_ptr.offset(1);
            let mut point_count: c_int = 0;
            let mut points_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
            
            if Tcl_ListObjGetElements(interp, points_obj, &mut point_count, &mut points_ptr) == TCL_ERROR as c_int {
                set_tcl_result_string(interp, &format!("Invalid points list for dataset {}", i));
                return TCL_ERROR as c_int;
            }
            
            let mut data_points: Vec<(f64, f64)> = Vec::new();
            for j in 0..point_count {
                let point_obj = *points_ptr.offset(j as isize);
                let mut coord_count: c_int = 0;
                let mut coord_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
                
                if Tcl_ListObjGetElements(interp, point_obj, &mut coord_count, &mut coord_ptr) != TCL_OK as c_int || coord_count != 2 {
                    set_tcl_result_string(interp, &format!("Invalid point format at dataset {} point {}", i, j));
                    return TCL_ERROR as c_int;
                }
                
                let x_obj = *coord_ptr.offset(0);
                let x_ptr = Tcl_GetString(x_obj);
                let x_str = CStr::from_ptr(x_ptr).to_string_lossy();
                let x: f64 = match x_str.parse() {
                    Ok(v) => v,
                    Err(_) => {
                        set_tcl_result_string(interp, &format!("Invalid x value at dataset {} point {}", i, j));
                        return TCL_ERROR as c_int;
                    }
                };
                
                let y_obj = *coord_ptr.offset(1);
                let y_ptr = Tcl_GetString(y_obj);
                let y_str = CStr::from_ptr(y_ptr).to_string_lossy();
                let y: f64 = match y_str.parse() {
                    Ok(v) => v,
                    Err(_) => {
                        set_tcl_result_string(interp, &format!("Invalid y value at dataset {} point {}", i, j));
                        return TCL_ERROR as c_int;
                    }
                };
                
                data_points.push((x, y));
            }
            
            all_data_storage.push(data_points);
        }
        
        // Create datasets with references to stored data
        for (i, data) in all_data_storage.iter().enumerate() {
            let name = format!("Series {}", i + 1);
            let dataset = Dataset::default()
                .name(name)
                .marker(symbols::Marker::Dot)
                .style(Style::default().fg(Color::Cyan))
                .data(data.as_slice());
            all_datasets.push(dataset);
        }
        
        let title = if objc >= 3 {
            let title_obj = *objv.offset(2);
            let title_ptr = Tcl_GetString(title_obj);
            let title_cstr = CStr::from_ptr(title_ptr);
            title_cstr.to_string_lossy().to_string()
        } else {
            "Chart".to_string()
        };
        
        // Calculate bounds from data
        let mut min_x = f64::MAX;
        let mut max_x = f64::MIN;
        let mut min_y = f64::MAX;
        let mut max_y = f64::MIN;
        
        for data in &all_data_storage {
            for (x, y) in data {
                if *x < min_x { min_x = *x; }
                if *x > max_x { max_x = *x; }
                if *y < min_y { min_y = *y; }
                if *y > max_y { max_y = *y; }
            }
        }
        
        // Add some padding
        let x_range = max_x - min_x;
        let y_range = max_y - min_y;
        min_x -= x_range * 0.1;
        max_x += x_range * 0.1;
        min_y -= y_range * 0.1;
        max_y += y_range * 0.1;
        
        let chart = Chart::new(all_datasets)
            .block(Block::default().borders(Borders::ALL).title(title.as_str()))
            .x_axis(Axis::default()
                .title("X")
                .style(Style::default().fg(Color::Gray))
                .bounds([min_x, max_x]))
            .y_axis(Axis::default()
                .title("Y")
                .style(Style::default().fg(Color::Gray))
                .bounds([min_y, max_y]));
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(chart, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render chart");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn tabs_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 3 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::tabs titles selected\"");
            return TCL_ERROR as c_int;
        }
        
        let titles_obj = *objv.offset(1);
        let mut title_count: c_int = 0;
        let mut titles_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
        
        if Tcl_ListObjGetElements(interp, titles_obj, &mut title_count, &mut titles_ptr) == TCL_ERROR as c_int {
            set_tcl_result_string(interp, "Invalid titles list format");
            return TCL_ERROR as c_int;
        }
        
        let mut titles: Vec<Line> = Vec::new();
        let mut title_strings: Vec<String> = Vec::new();
        for i in 0..title_count {
            let title_obj = *titles_ptr.offset(i as isize);
            let title_ptr = Tcl_GetString(title_obj);
            let title_cstr = CStr::from_ptr(title_ptr);
            title_strings.push(title_cstr.to_string_lossy().to_string());
        }
        for title_str in &title_strings {
            titles.push(Line::from(title_str.as_str()));
        }
        
        let selected_obj = *objv.offset(2);
        let selected_ptr = Tcl_GetString(selected_obj);
        let selected_str = CStr::from_ptr(selected_ptr).to_string_lossy();
        let selected: usize = match selected_str.parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid selected index");
                return TCL_ERROR as c_int;
            }
        };
        
        if selected >= titles.len() {
            set_tcl_result_string(interp, "Selected index out of range");
            return TCL_ERROR as c_int;
        }
        
        let tabs = Tabs::new(titles)
            .block(Block::default().borders(Borders::ALL))
            .select(selected)
            .style(Style::default())
            .highlight_style(Style::default().add_modifier(Modifier::BOLD));
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(tabs, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render tabs");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn clear_cmd(
    _client_data: *mut std::ffi::c_void,
    _interp: *mut Tcl_Interp,
    _objc: c_int,
    _objv: *const *mut Tcl_Obj,
) -> c_int {
    let mut terminal_guard = TERMINAL.lock().unwrap();
    if let Some(ref mut terminal) = *terminal_guard {
        if terminal.clear().is_err() {
            return TCL_ERROR as c_int;
        }
    }
    TCL_OK as c_int
}


extern "C" fn scrollbar_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 4 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::scrollbar orientation content_length viewport_start viewport_length\"");
            return TCL_ERROR as c_int;
        }
        
        let orient_obj = *objv.offset(1);
        let orient_ptr = Tcl_GetString(orient_obj);
        let orient_str = CStr::from_ptr(orient_ptr).to_string_lossy();
        let orientation = if orient_str.to_lowercase() == "vertical" || orient_str == "v" {
            ScrollbarOrientation::VerticalRight
        } else {
            ScrollbarOrientation::HorizontalBottom
        };
        
        let content_len_obj = *objv.offset(2);
        let content_len_ptr = Tcl_GetString(content_len_obj);
        let content_len_str = CStr::from_ptr(content_len_ptr).to_string_lossy();
        let content_length: usize = match content_len_str.parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid content_length");
                return TCL_ERROR as c_int;
            }
        };
        
        let viewport_start_obj = *objv.offset(3);
        let viewport_start_ptr = Tcl_GetString(viewport_start_obj);
        let viewport_start_str = CStr::from_ptr(viewport_start_ptr).to_string_lossy();
        let viewport_start: usize = match viewport_start_str.parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid viewport_start");
                return TCL_ERROR as c_int;
            }
        };
        
        let viewport_len_obj = *objv.offset(4);
        let viewport_len_ptr = Tcl_GetString(viewport_len_obj);
        let viewport_len_str = CStr::from_ptr(viewport_len_ptr).to_string_lossy();
        let viewport_length: usize = match viewport_len_str.parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid viewport_length");
                return TCL_ERROR as c_int;
            }
        };
        
        let scrollbar = Scrollbar::default()
            .orientation(orientation);
        
        let mut state = ScrollbarState::new(content_length)
            .viewport_content_length(viewport_length)
            .position(viewport_start);
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_stateful_widget(scrollbar, size, &mut state);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render scrollbar");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn layout_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 3 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::layout direction constraints\"");
            return TCL_ERROR as c_int;
        }
        
        let direction_obj = *objv.offset(1);
        let direction_ptr = Tcl_GetString(direction_obj);
        let direction_str = CStr::from_ptr(direction_ptr).to_string_lossy().to_lowercase();
        
        let constraints_obj = *objv.offset(2);
        let mut constraint_count: c_int = 0;
        let mut constraints_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
        
        if Tcl_ListObjGetElements(interp, constraints_obj, &mut constraint_count, &mut constraints_ptr) == TCL_ERROR as c_int {
            set_tcl_result_string(interp, "Invalid constraints list format");
            return TCL_ERROR as c_int;
        }
        
        let mut constraints: Vec<Constraint> = Vec::new();
        for i in 0..constraint_count {
            let constraint_obj = *constraints_ptr.offset(i as isize);
            let constraint_ptr = Tcl_GetString(constraint_obj);
            let constraint_str = CStr::from_ptr(constraint_ptr).to_string_lossy();
            
            if constraint_str.starts_with("Percentage(") {
                let pct_str = constraint_str.trim_start_matches("Percentage(").trim_end_matches(")");
                if let Ok(pct) = pct_str.parse::<u16>() {
                    constraints.push(Constraint::Percentage(pct));
                }
            } else if constraint_str.starts_with("Length(") {
                let len_str = constraint_str.trim_start_matches("Length(").trim_end_matches(")");
                if let Ok(len) = len_str.parse::<u16>() {
                    constraints.push(Constraint::Length(len));
                }
            } else if constraint_str == "Min(0)" || constraint_str == "Min" {
                constraints.push(Constraint::Min(0));
            } else if constraint_str == "Max(100)" || constraint_str == "Max" {
                constraints.push(Constraint::Max(100));
            } else {
                constraints.push(Constraint::Percentage(100 / constraint_count as u16));
            }
        }
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                let chunks = if direction_str == "horizontal" || direction_str == "h" {
                    Layout::default()
                        .direction(Direction::Horizontal)
                        .constraints(constraints.as_slice())
                        .split(size)
                } else {
                    Layout::default()
                        .direction(Direction::Vertical)
                        .constraints(constraints.as_slice())
                        .split(size)
                };
                
                for (i, chunk) in chunks.iter().enumerate() {
                    let block = Block::default()
                        .borders(Borders::ALL)
                        .title(format!("Area {}", i + 1));
                    f.render_widget(block, *chunk);
                }
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render layout");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn paragraph_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::paragraph text ?title? ?alignment?\"");
            return TCL_ERROR as c_int;
        }
        
        let text_obj = *objv.offset(1);
        let text_ptr = Tcl_GetString(text_obj);
        let text_cstr = CStr::from_ptr(text_ptr);
        let text = text_cstr.to_string_lossy().to_string();
        
        let title = if objc >= 3 {
            let title_obj = *objv.offset(2);
            let title_ptr = Tcl_GetString(title_obj);
            let title_cstr = CStr::from_ptr(title_ptr);
            Some(title_cstr.to_string_lossy().to_string())
        } else {
            None
        };
        
        let alignment = if objc >= 4 {
            let align_obj = *objv.offset(3);
            let align_ptr = Tcl_GetString(align_obj);
            let align_str = CStr::from_ptr(align_ptr).to_string_lossy().to_lowercase();
            match align_str.as_str() {
                "left" | "l" => Alignment::Left,
                "center" | "c" => Alignment::Center,
                "right" | "r" => Alignment::Right,
                _ => Alignment::Left,
            }
        } else {
            Alignment::Left
        };
        
        let mut paragraph = Paragraph::new(text.as_str())
            .wrap(Wrap { trim: true })
            .alignment(alignment);
        
        if let Some(ref t) = title {
            paragraph = paragraph.block(Block::default().borders(Borders::ALL).title(t.as_str()));
        }
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(paragraph, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render paragraph");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn block_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        let title = if objc >= 2 {
            let title_obj = *objv.offset(1);
            let title_ptr = Tcl_GetString(title_obj);
            let title_cstr = CStr::from_ptr(title_ptr);
            Some(title_cstr.to_string_lossy().to_string())
        } else {
            None
        };
        
        let borders = if objc >= 3 {
            let borders_obj = *objv.offset(2);
            let borders_ptr = Tcl_GetString(borders_obj);
            let borders_str = CStr::from_ptr(borders_ptr).to_string_lossy().to_lowercase();
            
            // Parse border specification
            if borders_str == "none" || borders_str == "0" {
                Borders::NONE
            } else if borders_str == "all" || borders_str == "1" {
                Borders::ALL
            } else {
                // Parse custom borders like "top|bottom" or "left|right|top"
                let mut custom_borders = Borders::NONE;
                for part in borders_str.split('|') {
                    match part.trim() {
                        "top" | "t" => custom_borders |= Borders::TOP,
                        "bottom" | "b" => custom_borders |= Borders::BOTTOM,
                        "left" | "l" => custom_borders |= Borders::LEFT,
                        "right" | "r" => custom_borders |= Borders::RIGHT,
                        _ => {}
                    }
                }
                if custom_borders == Borders::NONE {
                    Borders::ALL // Default if invalid
                } else {
                    custom_borders
                }
            }
        } else {
            Borders::ALL
        };
        
        let mut block = Block::default().borders(borders);
        if let Some(ref t) = title {
            block = block.title(t.as_str()).title_alignment(Alignment::Center);
        }
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(block, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render block");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn read_key_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    _objc: c_int,
    _objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        loop {
            match read_event() {
                Ok(Event::Key(key_event)) if key_event.kind == KeyEventKind::Press => {
                    let key_str = format_key_event(&key_event);
                    if !key_str.is_empty() {
                        set_tcl_result_string(interp, &key_str);
                        return TCL_OK as c_int;
                    }
                }
                Ok(_) => {} // Ignore non-key events
                Err(_) => {} // Ignore errors, keep waiting
            }
        }
    }
}

extern "C" fn poll_key_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        let timeout_ms = if objc >= 2 {
            let timeout_obj = *objv.offset(1);
            let timeout_ptr = Tcl_GetString(timeout_obj);
            let timeout_str = CStr::from_ptr(timeout_ptr).to_string_lossy();
            match timeout_str.parse::<u64>() {
                Ok(v) => v,
                Err(_) => {
                    set_tcl_result_string(interp, "Invalid timeout value");
                    return TCL_ERROR as c_int;
                }
            }
        } else {
            0
        };
        
        // Poll for events with timeout
        if event::poll(Duration::from_millis(timeout_ms)).unwrap_or(false) {
            match read_event() {
                Ok(Event::Key(key_event)) if key_event.kind == KeyEventKind::Press => {
                    let key_str = format_key_event(&key_event);
                    if !key_str.is_empty() {
                        set_tcl_result_string(interp, &key_str);
                        return TCL_OK as c_int;
                    }
                }
                Ok(_) => {} // Ignore non-key events
                Err(_) => {} // Ignore errors
            }
        }
        
        // No key found - return empty result
        set_tcl_result_string(interp, "");
        TCL_OK as c_int
    }
}

extern "C" fn wait_key_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    _objc: c_int,
    _objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        loop {
            match read_event() {
                Ok(Event::Key(key_event)) if key_event.kind == KeyEventKind::Press => {
                    let key_str = format_key_event(&key_event);
                    if !key_str.is_empty() {
                        set_tcl_result_string(interp, &key_str);
                        return TCL_OK as c_int;
                    }
                }
                Ok(_) => {} // Ignore non-key events
                Err(_) => {} // Ignore errors
            }
        }
    }
}

extern "C" fn poll_mouse_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        let timeout_ms = if objc >= 2 {
            let timeout_obj = *objv.offset(1);
            let timeout_ptr = Tcl_GetString(timeout_obj);
            let timeout_str = CStr::from_ptr(timeout_ptr).to_string_lossy();
            match timeout_str.parse::<u64>() {
                Ok(v) => v,
                Err(_) => {
                    set_tcl_result_string(interp, "Invalid timeout value");
                    return TCL_ERROR as c_int;
                }
            }
        } else {
            0
        };
        
        // Keep polling until we find a mouse event or timeout
        let start = std::time::Instant::now();
        let timeout_duration = Duration::from_millis(timeout_ms);
        
        loop {
            let elapsed = start.elapsed();
            if elapsed >= timeout_duration {
                // Timeout - return empty
                set_tcl_result_string(interp, "");
                return TCL_OK as c_int;
            }
            
            let remaining = timeout_duration - elapsed;
            let poll_time = if remaining.as_millis() > 10 {
                Duration::from_millis(10) // Poll in small chunks
            } else {
                remaining
            };
            
            if event::poll(poll_time).unwrap_or(false) {
                match read_event() {
                    Ok(Event::Mouse(mouse_event)) => {
                        let mouse_str = format_mouse_event(&mouse_event);
                        if !mouse_str.is_empty() {
                            set_tcl_result_string(interp, &mouse_str);
                            return TCL_OK as c_int;
                        }
                    }
                    Ok(_) => {
                        // Non-mouse event (keyboard, etc.) - ignore and keep polling
                        continue;
                    }
                    Err(_) => {
                        // Error - ignore and keep polling
                        continue;
                    }
                }
            }
        }
    }
}

extern "C" fn poll_event_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        let timeout_ms = if objc >= 2 {
            let timeout_obj = *objv.offset(1);
            let timeout_ptr = Tcl_GetString(timeout_obj);
            let timeout_str = CStr::from_ptr(timeout_ptr).to_string_lossy();
            match timeout_str.parse::<u64>() {
                Ok(v) => v,
                Err(_) => {
                    set_tcl_result_string(interp, "Invalid timeout value");
                    return TCL_ERROR as c_int;
                }
            }
        } else {
            0
        };
        
        // Poll for ANY event (mouse or keyboard)
        if event::poll(Duration::from_millis(timeout_ms)).unwrap_or(false) {
            match read_event() {
                Ok(Event::Mouse(mouse_event)) => {
                    let mouse_str = format_mouse_event(&mouse_event);
                    if !mouse_str.is_empty() {
                        // Return "mouse <event>"
                        set_tcl_result_string(interp, &format!("mouse {}", mouse_str));
                        return TCL_OK as c_int;
                    }
                }
                Ok(Event::Key(key_event)) if key_event.kind == KeyEventKind::Press => {
                    let key_str = format_key_event(&key_event);
                    if !key_str.is_empty() {
                        // Return as TCL list: {key <keyname>}
                        // TCL lists handle all characters including spaces properly
                        let list_str = format!("key {{{}}}", key_str);
                        set_tcl_result_string(interp, &list_str);
                        return TCL_OK as c_int;
                    }
                }
                Ok(_) => {} // Ignore other events
                Err(_) => {} // Ignore errors
            }
        }
        
        // No event found - return empty result
        set_tcl_result_string(interp, "");
        TCL_OK as c_int
    }
}

extern "C" fn wait_event_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    _objc: c_int,
    _objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        // Block until an event arrives (no timeout)
        loop {
            match read_event() {
                Ok(Event::Mouse(mouse_event)) => {
                    let mouse_str = format_mouse_event(&mouse_event);
                    if !mouse_str.is_empty() {
                        set_tcl_result_string(interp, &format!("mouse {}", mouse_str));
                        return TCL_OK as c_int;
                    }
                }
                Ok(Event::Key(key_event)) if key_event.kind == KeyEventKind::Press => {
                    let key_str = format_key_event(&key_event);
                    if !key_str.is_empty() {
                        // Return as TCL list: {key <keyname>}
                        let list_str = format!("key {{{}}}", key_str);
                        set_tcl_result_string(interp, &list_str);
                        return TCL_OK as c_int;
                    }
                }
                Ok(_) => {} // Ignore other events, keep waiting
                Err(_) => {} // Ignore errors, keep waiting
            }
        }
    }
}

// ============================================================================
// CALENDAR WIDGET
// ============================================================================

extern "C" fn calendar_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 3 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::calendar year month ?selected_day? ?title?\"");
            return TCL_ERROR as c_int;
        }
        
        // Parse year
        let year_obj = *objv.offset(1);
        let year_ptr = Tcl_GetString(year_obj);
        let year_str = CStr::from_ptr(year_ptr).to_string_lossy();
        let year: i32 = match year_str.parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid year value");
                return TCL_ERROR as c_int;
            }
        };
        
        // Parse month (1-12)
        let month_obj = *objv.offset(2);
        let month_ptr = Tcl_GetString(month_obj);
        let month_str = CStr::from_ptr(month_ptr).to_string_lossy();
        let month_num: u8 = match month_str.parse() {
            Ok(v) if v >= 1 && v <= 12 => v,
            _ => {
                set_tcl_result_string(interp, "Invalid month value (must be 1-12)");
                return TCL_ERROR as c_int;
            }
        };
        
        let month = match month_num {
            1 => Month::January,
            2 => Month::February,
            3 => Month::March,
            4 => Month::April,
            5 => Month::May,
            6 => Month::June,
            7 => Month::July,
            8 => Month::August,
            9 => Month::September,
            10 => Month::October,
            11 => Month::November,
            12 => Month::December,
            _ => Month::January,
        };
        
        // Parse optional selected day
        let selected_date = if objc >= 4 {
            let day_obj = *objv.offset(3);
            let day_ptr = Tcl_GetString(day_obj);
            let day_str = CStr::from_ptr(day_ptr).to_string_lossy();
            if let Ok(day) = day_str.parse::<u8>() {
                Date::from_calendar_date(year, month, day).ok()
            } else {
                None
            }
        } else {
            None
        };
        
        // Parse optional title
        let title = if objc >= 5 {
            let title_obj = *objv.offset(4);
            let title_ptr = Tcl_GetString(title_obj);
            let title_cstr = CStr::from_ptr(title_ptr);
            Some(title_cstr.to_string_lossy().to_string())
        } else {
            None
        };
        
        // Create calendar widget
        let date = Date::from_calendar_date(year, month, 1).unwrap_or_else(|_| {
            OffsetDateTime::now_utc().date()
        });
        
        let mut calendar = Monthly::new(date, CalendarEventStore::default())
            .show_month_header(Style::default().add_modifier(Modifier::BOLD))
            .show_weekdays_header(Style::default().add_modifier(Modifier::ITALIC));
        
        if let Some(sel_date) = selected_date {
            calendar = calendar.show_surrounding(Style::default().fg(Color::DarkGray));
        }
        
        // Wrap in block if title provided
        if let Some(ref t) = title {
            calendar = calendar.block(Block::default().borders(Borders::ALL).title(t.as_str()));
        }
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_widget(calendar, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render calendar");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

// ============================================================================
// STYLING SYSTEM
// ============================================================================

extern "C" fn style_create_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::style::create name ?fg? ?bg? ?modifiers?\"");
            return TCL_ERROR as c_int;
        }
        
        // Parse style name
        let name_obj = *objv.offset(1);
        let name_ptr = Tcl_GetString(name_obj);
        let name = CStr::from_ptr(name_ptr).to_string_lossy().to_string();
        
        let mut style = Style::default();
        
        // Parse optional foreground color
        if objc >= 3 {
            let fg_obj = *objv.offset(2);
            let fg_ptr = Tcl_GetString(fg_obj);
            let fg_str = CStr::from_ptr(fg_ptr).to_string_lossy().to_lowercase();
            if let Some(color) = parse_color(&fg_str) {
                style = style.fg(color);
            }
        }
        
        // Parse optional background color
        if objc >= 4 {
            let bg_obj = *objv.offset(3);
            let bg_ptr = Tcl_GetString(bg_obj);
            let bg_str = CStr::from_ptr(bg_ptr).to_string_lossy().to_lowercase();
            if let Some(color) = parse_color(&bg_str) {
                style = style.bg(color);
            }
        }
        
        // Parse optional modifiers
        if objc >= 5 {
            let mod_obj = *objv.offset(4);
            let mod_ptr = Tcl_GetString(mod_obj);
            let mod_str = CStr::from_ptr(mod_ptr).to_string_lossy().to_lowercase();
            
            for modifier in mod_str.split('|') {
                match modifier.trim() {
                    "bold" => style = style.add_modifier(Modifier::BOLD),
                    "italic" => style = style.add_modifier(Modifier::ITALIC),
                    "underlined" => style = style.add_modifier(Modifier::UNDERLINED),
                    "dim" => style = style.add_modifier(Modifier::DIM),
                    "reversed" => style = style.add_modifier(Modifier::REVERSED),
                    "crossed_out" => style = style.add_modifier(Modifier::CROSSED_OUT),
                    _ => {}
                }
            }
        }
        
        // Store style
        let mut styles = STYLES.lock().unwrap();
        styles.insert(name.clone(), style);
        
        set_tcl_result_string(interp, &name);
        TCL_OK as c_int
    }
}

extern "C" fn style_get_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::style::get name\"");
            return TCL_ERROR as c_int;
        }
        
        let name_obj = *objv.offset(1);
        let name_ptr = Tcl_GetString(name_obj);
        let name = CStr::from_ptr(name_ptr).to_string_lossy();
        
        let styles = STYLES.lock().unwrap();
        if styles.contains_key(name.as_ref()) {
            set_tcl_result_string(interp, &name);
        } else {
            set_tcl_result_string(interp, "Style not found");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

fn parse_color(color_str: &str) -> Option<Color> {
    match color_str {
        "black" => Some(Color::Black),
        "red" => Some(Color::Red),
        "green" => Some(Color::Green),
        "yellow" => Some(Color::Yellow),
        "blue" => Some(Color::Blue),
        "magenta" => Some(Color::Magenta),
        "cyan" => Some(Color::Cyan),
        "gray" | "grey" => Some(Color::Gray),
        "darkgray" | "darkgrey" => Some(Color::DarkGray),
        "lightred" => Some(Color::LightRed),
        "lightgreen" => Some(Color::LightGreen),
        "lightyellow" => Some(Color::LightYellow),
        "lightblue" => Some(Color::LightBlue),
        "lightmagenta" => Some(Color::LightMagenta),
        "lightcyan" => Some(Color::LightCyan),
        "white" => Some(Color::White),
        _ => None,
    }
}

// ============================================================================
// STATEFUL WIDGETS - LIST
// ============================================================================

extern "C" fn list_state_create_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::list::state::create state_id\"");
            return TCL_ERROR as c_int;
        }
        
        let state_id_obj = *objv.offset(1);
        let state_id_ptr = Tcl_GetString(state_id_obj);
        let state_id = CStr::from_ptr(state_id_ptr).to_string_lossy().to_string();
        
        let mut states = WIDGET_STATES.lock().unwrap();
        states.insert(state_id.clone(), WidgetState::List { selected: None });
        
        set_tcl_result_string(interp, &state_id);
        TCL_OK as c_int
    }
}

extern "C" fn list_state_select_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 3 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::list::state::select state_id index\"");
            return TCL_ERROR as c_int;
        }
        
        let state_id_obj = *objv.offset(1);
        let state_id_ptr = Tcl_GetString(state_id_obj);
        let state_id = CStr::from_ptr(state_id_ptr).to_string_lossy();
        
        let index_obj = *objv.offset(2);
        let index_ptr = Tcl_GetString(index_obj);
        let index_str = CStr::from_ptr(index_ptr).to_string_lossy();
        let index: usize = match index_str.parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid index value");
                return TCL_ERROR as c_int;
            }
        };
        
        let mut states = WIDGET_STATES.lock().unwrap();
        if let Some(state) = states.get_mut(state_id.as_ref()) {
            if let WidgetState::List { ref mut selected } = state {
                *selected = Some(index);
            }
        } else {
            set_tcl_result_string(interp, "State not found");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn list_stateful_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 3 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::list::stateful items state_id ?title? ?style_name?\"");
            return TCL_ERROR as c_int;
        }
        
        // Parse items
        let items_obj = *objv.offset(1);
        let mut item_count: c_int = 0;
        let mut items_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
        
        if Tcl_ListObjGetElements(interp, items_obj, &mut item_count, &mut items_ptr) == TCL_ERROR as c_int {
            set_tcl_result_string(interp, "Invalid list format");
            return TCL_ERROR as c_int;
        }
        
        let mut items: Vec<String> = Vec::new();
        for i in 0..item_count {
            let item_obj = *items_ptr.offset(i as isize);
            items.push(tcl_obj_to_string(item_obj));
        }
        
        // Parse state_id
        let state_id_obj = *objv.offset(2);
        let state_id = tcl_obj_to_string(state_id_obj);
        
        // Get selected index from state
        let states = WIDGET_STATES.lock().unwrap();
        let selected_idx = if let Some(state) = states.get(state_id.as_str()) {
            if let WidgetState::List { selected } = state {
                *selected
            } else {
                None
            }
        } else {
            None
        };
        drop(states);
        
        // Parse optional title
        let title = if objc >= 4 {
            let title_obj = *objv.offset(3);
            tcl_obj_to_string(title_obj)
        } else {
            "List".to_string()
        };
        
        // Parse optional style
        let highlight_style = if objc >= 5 {
            let style_name_obj = *objv.offset(4);
            let style_name = tcl_obj_to_string(style_name_obj);
            
            let styles = STYLES.lock().unwrap();
            styles.get(style_name.as_str()).cloned().unwrap_or_else(|| {
                Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)
            })
        } else {
            Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)
        };
        
        // Create list items
        let list_items: Vec<ListItem> = items.iter().map(|s| {
            ListItem::new(s.as_str())
        }).collect();
        
        let list = List::new(list_items)
            .block(Block::default().borders(Borders::ALL).title(title.as_str()))
            .highlight_style(highlight_style)
            .highlight_symbol("> ");
        
        // Create a ListState for rendering
        let mut list_state = ratatui::widgets::ListState::default();
        if let Some(idx) = selected_idx {
            list_state.select(Some(idx));
        }
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_stateful_widget(list, size, &mut list_state);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render list");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

// ============================================================================
// STATEFUL WIDGETS - TABLE
// ============================================================================

extern "C" fn table_state_create_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::table::state::create state_id\"");
            return TCL_ERROR as c_int;
        }
        
        let state_id_obj = *objv.offset(1);
        let state_id_ptr = Tcl_GetString(state_id_obj);
        let state_id = CStr::from_ptr(state_id_ptr).to_string_lossy().to_string();
        
        let mut states = WIDGET_STATES.lock().unwrap();
        states.insert(state_id.clone(), WidgetState::Table { selected: None, offset: 0 });
        
        set_tcl_result_string(interp, &state_id);
        TCL_OK as c_int
    }
}

extern "C" fn table_state_select_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 3 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::table::state::select state_id index\"");
            return TCL_ERROR as c_int;
        }
        
        let state_id_obj = *objv.offset(1);
        let state_id_ptr = Tcl_GetString(state_id_obj);
        let state_id = CStr::from_ptr(state_id_ptr).to_string_lossy();
        
        let index_obj = *objv.offset(2);
        let index_ptr = Tcl_GetString(index_obj);
        let index_str = CStr::from_ptr(index_ptr).to_string_lossy();
        let index: usize = match index_str.parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid index value");
                return TCL_ERROR as c_int;
            }
        };
        
        let mut states = WIDGET_STATES.lock().unwrap();
        if let Some(state) = states.get_mut(state_id.as_ref()) {
            if let WidgetState::Table { ref mut selected, .. } = state {
                *selected = Some(index);
            }
        } else {
            set_tcl_result_string(interp, "State not found");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

extern "C" fn table_stateful_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 3 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::table::stateful rows state_id ?title? ?style_name?\"");
            return TCL_ERROR as c_int;
        }
        
        // Parse rows
        let rows_obj = *objv.offset(1);
        let mut row_count: c_int = 0;
        let mut rows_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
        
        if Tcl_ListObjGetElements(interp, rows_obj, &mut row_count, &mut rows_ptr) == TCL_ERROR as c_int {
            set_tcl_result_string(interp, "Invalid rows list format");
            return TCL_ERROR as c_int;
        }
        
        let mut table_rows: Vec<Row> = Vec::new();
        let mut first_row_cell_count: usize = 0;
        let mut all_cell_strings: Vec<Vec<String>> = Vec::new();
        
        for i in 0..row_count {
            let row_obj = *rows_ptr.offset(i as isize);
            let mut cell_count: c_int = 0;
            let mut cells_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
            
            if Tcl_ListObjGetElements(interp, row_obj, &mut cell_count, &mut cells_ptr) == TCL_ERROR as c_int {
                set_tcl_result_string(interp, &format!("Invalid row {} format", i));
                return TCL_ERROR as c_int;
            }
            
            if i == 0 {
                first_row_cell_count = cell_count as usize;
            }
            
            let mut row_strings: Vec<String> = Vec::new();
            for j in 0..cell_count {
                let cell_obj = *cells_ptr.offset(j as isize);
                row_strings.push(tcl_obj_to_string(cell_obj));
            }
            all_cell_strings.push(row_strings);
        }
        
        // Parse state_id
        let state_id_obj = *objv.offset(2);
        let state_id = tcl_obj_to_string(state_id_obj);
        
        // Get selected index from state
        let states = WIDGET_STATES.lock().unwrap();
        let selected_idx = if let Some(state) = states.get(state_id.as_str()) {
            if let WidgetState::Table { selected, .. } = state {
                *selected
            } else {
                None
            }
        } else {
            None
        };
        drop(states);
        
        // Parse optional title
        let title = if objc >= 4 {
            let title_obj = *objv.offset(3);
            tcl_obj_to_string(title_obj)
        } else {
            "Table".to_string()
        };
        
        // Parse optional style
        let highlight_style = if objc >= 5 {
            let style_name_obj = *objv.offset(4);
            let style_name = tcl_obj_to_string(style_name_obj);
            
            let styles = STYLES.lock().unwrap();
            styles.get(style_name.as_str()).cloned().unwrap_or_else(|| {
                Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)
            })
        } else {
            Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)
        };
        
        // Create rows
        for row_strings in all_cell_strings.iter() {
            let cells: Vec<Cell> = row_strings.iter().map(|s| Cell::from(s.as_str())).collect();
            table_rows.push(Row::new(cells));
        }
        
        let widths = if first_row_cell_count == 0 {
            vec![]
        } else {
            vec![Constraint::Percentage(100 / first_row_cell_count as u16); first_row_cell_count]
        };
        
        let header = if first_row_cell_count > 0 {
            let header_cells: Vec<Cell> = (0..first_row_cell_count)
                .map(|i| Cell::from(format!("Column {}", i + 1)))
                .collect();
            Some(Row::new(header_cells).style(Style::default().add_modifier(Modifier::BOLD)))
        } else {
            None
        };
        
        let mut table = Table::new(table_rows, widths)
            .block(Block::default().borders(Borders::ALL).title(title.as_str()))
            .highlight_style(highlight_style)
            .highlight_symbol(">> ");
        if let Some(h) = header {
            table = table.header(h);
        }
        
        // Create a TableState for rendering
        let mut table_state = ratatui::widgets::TableState::default();
        if let Some(idx) = selected_idx {
            table_state.select(Some(idx));
        }
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                f.render_stateful_widget(table, size, &mut table_state);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to render table");
                return TCL_ERROR as c_int;
            }
        } else {
            set_tcl_result_string(interp, "Terminal not initialized. Call ratatui::init first.");
            return TCL_ERROR as c_int;
        }
        
        TCL_OK as c_int
    }
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

fn format_mouse_event(mouse_event: &MouseEvent) -> String {
    let col = mouse_event.column;
    let row = mouse_event.row;
    
    match mouse_event.kind {
        MouseEventKind::Down(button) => {
            let button_str = match button {
                MouseButton::Left => "left",
                MouseButton::Right => "right",
                MouseButton::Middle => "middle",
            };
            format!("down {} {} {}", col, row, button_str)
        }
        MouseEventKind::Up(button) => {
            let button_str = match button {
                MouseButton::Left => "left",
                MouseButton::Right => "right",
                MouseButton::Middle => "middle",
            };
            format!("up {} {} {}", col, row, button_str)
        }
        MouseEventKind::Drag(button) => {
            let button_str = match button {
                MouseButton::Left => "left",
                MouseButton::Right => "right",
                MouseButton::Middle => "middle",
            };
            format!("drag {} {} {}", col, row, button_str)
        }
        MouseEventKind::Moved => {
            format!("move {} {}", col, row)
        }
        MouseEventKind::ScrollDown => {
            format!("scroll {} {} down", col, row)
        }
        MouseEventKind::ScrollUp => {
            format!("scroll {} {} up", col, row)
        }
        MouseEventKind::ScrollLeft => {
            format!("scroll {} {} left", col, row)
        }
        MouseEventKind::ScrollRight => {
            format!("scroll {} {} right", col, row)
        }
    }
}

fn format_key_event(key_event: &KeyEvent) -> String {
    let has_ctrl = key_event.modifiers.contains(KeyModifiers::CONTROL);
    let has_alt = key_event.modifiers.contains(KeyModifiers::ALT);
    let has_shift = key_event.modifiers.contains(KeyModifiers::SHIFT);
    
    // DEBUG: Log space key specifically
    if let KeyCode::Char(' ') = key_event.code {
        eprintln!("DEBUG: Space key detected! modifiers={:?}", key_event.modifiers);
    }
    
    match key_event.code {
        KeyCode::Char(c) => {
            eprintln!("DEBUG format_key_event: char='{}' byte={} ctrl={} alt={} shift={}", 
                     c, c as u32, has_ctrl, has_alt, has_shift);
            
            // Handle Ctrl+C specially for exit
            if has_ctrl && (c == 'c' || c == 'C') {
                return "Ctrl+c".to_string();
            }
            
            // Handle other Ctrl combinations
            if has_ctrl {
                return format!("Ctrl+{}", c);
            }
            
            // Handle Alt combinations
            if has_alt {
                return format!("Alt+{}", c);
            }
            
            // Regular character - just return it as-is
            // Rust char is always valid UTF-8, so no validation needed
            let result = c.to_string();
            eprintln!("DEBUG format_key_event: returning '{}'", result);
            result
        }
        KeyCode::Backspace => {
            let mut result = String::new();
            if has_ctrl { result.push_str("Ctrl+"); }
            if has_alt { result.push_str("Alt+"); }
            result.push_str("Backspace");
            result
        }
        KeyCode::Enter => {
            let mut result = String::new();
            if has_ctrl { result.push_str("Ctrl+"); }
            if has_alt { result.push_str("Alt+"); }
            result.push_str("Enter");
            result
        }
        KeyCode::Left => "Left".to_string(),
        KeyCode::Right => "Right".to_string(),
        KeyCode::Up => "Up".to_string(),
        KeyCode::Down => "Down".to_string(),
        KeyCode::Home => "Home".to_string(),
        KeyCode::End => "End".to_string(),
        KeyCode::PageUp => "PageUp".to_string(),
        KeyCode::PageDown => "PageDown".to_string(),
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::BackTab => "BackTab".to_string(),
        KeyCode::Delete => "Delete".to_string(),
        KeyCode::Insert => "Insert".to_string(),
        KeyCode::F(n) => format!("F{}", n),
        KeyCode::Null => String::new(),
        KeyCode::Esc => "Esc".to_string(),
        KeyCode::CapsLock => String::new(), // Skip lock keys
        KeyCode::ScrollLock => String::new(),
        KeyCode::NumLock => String::new(),
        KeyCode::PrintScreen => String::new(),
        KeyCode::Pause => String::new(),
        KeyCode::Menu => String::new(),
        KeyCode::KeypadBegin => String::new(),
        KeyCode::Media(_) => String::new(),
        KeyCode::Modifier(_) => String::new(),
    }
}

// Canvas commands
extern "C" fn canvas_create_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 6 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::canvas::create canvas_id x_min x_max y_min y_max\"");
            return TCL_ERROR as c_int;
        }
        
        let canvas_id_obj = *objv.offset(1);
        let canvas_id_ptr = Tcl_GetString(canvas_id_obj);
        let canvas_id = CStr::from_ptr(canvas_id_ptr).to_string_lossy().to_string();
        
        // Parse bounds
        let x_min_obj = *objv.offset(2);
        let x_min_ptr = Tcl_GetString(x_min_obj);
        let x_min: f64 = match CStr::from_ptr(x_min_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid x_min value");
                return TCL_ERROR as c_int;
            }
        };
        
        let x_max_obj = *objv.offset(3);
        let x_max_ptr = Tcl_GetString(x_max_obj);
        let x_max: f64 = match CStr::from_ptr(x_max_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid x_max value");
                return TCL_ERROR as c_int;
            }
        };
        
        let y_min_obj = *objv.offset(4);
        let y_min_ptr = Tcl_GetString(y_min_obj);
        let y_min: f64 = match CStr::from_ptr(y_min_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid y_min value");
                return TCL_ERROR as c_int;
            }
        };
        
        let y_max_obj = *objv.offset(5);
        let y_max_ptr = Tcl_GetString(y_max_obj);
        let y_max: f64 = match CStr::from_ptr(y_max_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid y_max value");
                return TCL_ERROR as c_int;
            }
        };
        
        let canvas_state = CanvasState {
            x_bounds: [x_min, x_max],
            y_bounds: [y_min, y_max],
            shapes: Vec::new(),
        };
        
        let mut canvas_states = CANVAS_STATES.lock().unwrap();
        canvas_states.insert(canvas_id, canvas_state);
        
        TCL_OK as c_int
    }
}

extern "C" fn canvas_line_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 6 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::canvas::line canvas_id x1 y1 x2 y2 ?color?\"");
            return TCL_ERROR as c_int;
        }
        
        let canvas_id_obj = *objv.offset(1);
        let canvas_id_ptr = Tcl_GetString(canvas_id_obj);
        let canvas_id = CStr::from_ptr(canvas_id_ptr).to_string_lossy().to_string();
        
        let x1_obj = *objv.offset(2);
        let x1_ptr = Tcl_GetString(x1_obj);
        let x1: f64 = match CStr::from_ptr(x1_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid x1 value");
                return TCL_ERROR as c_int;
            }
        };
        
        let y1_obj = *objv.offset(3);
        let y1_ptr = Tcl_GetString(y1_obj);
        let y1: f64 = match CStr::from_ptr(y1_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid y1 value");
                return TCL_ERROR as c_int;
            }
        };
        
        let x2_obj = *objv.offset(4);
        let x2_ptr = Tcl_GetString(x2_obj);
        let x2: f64 = match CStr::from_ptr(x2_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid x2 value");
                return TCL_ERROR as c_int;
            }
        };
        
        let y2_obj = *objv.offset(5);
        let y2_ptr = Tcl_GetString(y2_obj);
        let y2: f64 = match CStr::from_ptr(y2_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid y2 value");
                return TCL_ERROR as c_int;
            }
        };
        
        let color = if objc >= 7 {
            let color_obj = *objv.offset(6);
            let color_ptr = Tcl_GetString(color_obj);
            let color_str = CStr::from_ptr(color_ptr).to_string_lossy();
            match parse_color(&color_str) {
                Some(c) => c,
                None => {
                    set_tcl_result_string(interp, "Invalid color name");
                    return TCL_ERROR as c_int;
                }
            }
        } else {
            Color::White
        };
        
        let mut canvas_states = CANVAS_STATES.lock().unwrap();
        if let Some(canvas_state) = canvas_states.get_mut(&canvas_id) {
            canvas_state.shapes.push(CanvasShape::Line { x1, y1, x2, y2, color });
            TCL_OK as c_int
        } else {
            set_tcl_result_string(interp, "Canvas not found");
            TCL_ERROR as c_int
        }
    }
}

extern "C" fn canvas_rectangle_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 6 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::canvas::rectangle canvas_id x y width height ?color?\"");
            return TCL_ERROR as c_int;
        }
        
        let canvas_id_obj = *objv.offset(1);
        let canvas_id_ptr = Tcl_GetString(canvas_id_obj);
        let canvas_id = CStr::from_ptr(canvas_id_ptr).to_string_lossy().to_string();
        
        let x_obj = *objv.offset(2);
        let x_ptr = Tcl_GetString(x_obj);
        let x: f64 = match CStr::from_ptr(x_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid x value");
                return TCL_ERROR as c_int;
            }
        };
        
        let y_obj = *objv.offset(3);
        let y_ptr = Tcl_GetString(y_obj);
        let y: f64 = match CStr::from_ptr(y_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid y value");
                return TCL_ERROR as c_int;
            }
        };
        
        let width_obj = *objv.offset(4);
        let width_ptr = Tcl_GetString(width_obj);
        let width: f64 = match CStr::from_ptr(width_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid width value");
                return TCL_ERROR as c_int;
            }
        };
        
        let height_obj = *objv.offset(5);
        let height_ptr = Tcl_GetString(height_obj);
        let height: f64 = match CStr::from_ptr(height_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid height value");
                return TCL_ERROR as c_int;
            }
        };
        
        let color = if objc >= 7 {
            let color_obj = *objv.offset(6);
            let color_ptr = Tcl_GetString(color_obj);
            let color_str = CStr::from_ptr(color_ptr).to_string_lossy();
            match parse_color(&color_str) {
                Some(c) => c,
                None => {
                    set_tcl_result_string(interp, "Invalid color name");
                    return TCL_ERROR as c_int;
                }
            }
        } else {
            Color::White
        };
        
        let mut canvas_states = CANVAS_STATES.lock().unwrap();
        if let Some(canvas_state) = canvas_states.get_mut(&canvas_id) {
            canvas_state.shapes.push(CanvasShape::Rectangle { x, y, width, height, color });
            TCL_OK as c_int
        } else {
            set_tcl_result_string(interp, "Canvas not found");
            TCL_ERROR as c_int
        }
    }
}

extern "C" fn canvas_circle_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 5 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::canvas::circle canvas_id x y radius ?color?\"");
            return TCL_ERROR as c_int;
        }
        
        let canvas_id_obj = *objv.offset(1);
        let canvas_id_ptr = Tcl_GetString(canvas_id_obj);
        let canvas_id = CStr::from_ptr(canvas_id_ptr).to_string_lossy().to_string();
        
        let x_obj = *objv.offset(2);
        let x_ptr = Tcl_GetString(x_obj);
        let x: f64 = match CStr::from_ptr(x_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid x value");
                return TCL_ERROR as c_int;
            }
        };
        
        let y_obj = *objv.offset(3);
        let y_ptr = Tcl_GetString(y_obj);
        let y: f64 = match CStr::from_ptr(y_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid y value");
                return TCL_ERROR as c_int;
            }
        };
        
        let radius_obj = *objv.offset(4);
        let radius_ptr = Tcl_GetString(radius_obj);
        let radius: f64 = match CStr::from_ptr(radius_ptr).to_string_lossy().parse() {
            Ok(v) => v,
            Err(_) => {
                set_tcl_result_string(interp, "Invalid radius value");
                return TCL_ERROR as c_int;
            }
        };
        
        let color = if objc >= 6 {
            let color_obj = *objv.offset(5);
            let color_ptr = Tcl_GetString(color_obj);
            let color_str = CStr::from_ptr(color_ptr).to_string_lossy();
            match parse_color(&color_str) {
                Some(c) => c,
                None => {
                    set_tcl_result_string(interp, "Invalid color name");
                    return TCL_ERROR as c_int;
                }
            }
        } else {
            Color::White
        };
        
        let mut canvas_states = CANVAS_STATES.lock().unwrap();
        if let Some(canvas_state) = canvas_states.get_mut(&canvas_id) {
            canvas_state.shapes.push(CanvasShape::Circle { x, y, radius, color });
            TCL_OK as c_int
        } else {
            set_tcl_result_string(interp, "Canvas not found");
            TCL_ERROR as c_int
        }
    }
}

extern "C" fn canvas_points_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 3 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::canvas::points canvas_id points ?color?\"");
            return TCL_ERROR as c_int;
        }
        
        let canvas_id_obj = *objv.offset(1);
        let canvas_id_ptr = Tcl_GetString(canvas_id_obj);
        let canvas_id = CStr::from_ptr(canvas_id_ptr).to_string_lossy().to_string();
        
        // Parse points list
        let points_obj = *objv.offset(2);
        let mut point_count: c_int = 0;
        let mut points_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
        
        if Tcl_ListObjGetElements(interp, points_obj, &mut point_count, &mut points_ptr) == TCL_ERROR as c_int {
            set_tcl_result_string(interp, "Invalid points list format");
            return TCL_ERROR as c_int;
        }
        
        let mut points: Vec<(f64, f64)> = Vec::new();
        for i in 0..point_count {
            let point_obj = *points_ptr.offset(i as isize);
            let mut coord_count: c_int = 0;
            let mut coord_ptr: *mut *mut Tcl_Obj = ptr::null_mut();
            
            if Tcl_ListObjGetElements(interp, point_obj, &mut coord_count, &mut coord_ptr) != TCL_OK as c_int || coord_count != 2 {
                set_tcl_result_string(interp, &format!("Invalid point format at index {}", i));
                return TCL_ERROR as c_int;
            }
            
            let x_obj = *coord_ptr.offset(0);
            let x_ptr = Tcl_GetString(x_obj);
            let x: f64 = match CStr::from_ptr(x_ptr).to_string_lossy().parse() {
                Ok(v) => v,
                Err(_) => {
                    set_tcl_result_string(interp, &format!("Invalid x value at point {}", i));
                    return TCL_ERROR as c_int;
                }
            };
            
            let y_obj = *coord_ptr.offset(1);
            let y_ptr = Tcl_GetString(y_obj);
            let y: f64 = match CStr::from_ptr(y_ptr).to_string_lossy().parse() {
                Ok(v) => v,
                Err(_) => {
                    set_tcl_result_string(interp, &format!("Invalid y value at point {}", i));
                    return TCL_ERROR as c_int;
                }
            };
            
            points.push((x, y));
        }
        
        let color = if objc >= 4 {
            let color_obj = *objv.offset(3);
            let color_ptr = Tcl_GetString(color_obj);
            let color_str = CStr::from_ptr(color_ptr).to_string_lossy();
            match parse_color(&color_str) {
                Some(c) => c,
                None => {
                    set_tcl_result_string(interp, "Invalid color name");
                    return TCL_ERROR as c_int;
                }
            }
        } else {
            Color::White
        };
        
        let mut canvas_states = CANVAS_STATES.lock().unwrap();
        if let Some(canvas_state) = canvas_states.get_mut(&canvas_id) {
            canvas_state.shapes.push(CanvasShape::Points { points, color });
            TCL_OK as c_int
        } else {
            set_tcl_result_string(interp, "Canvas not found");
            TCL_ERROR as c_int
        }
    }
}

extern "C" fn canvas_clear_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::canvas::clear canvas_id\"");
            return TCL_ERROR as c_int;
        }
        
        let canvas_id_obj = *objv.offset(1);
        let canvas_id_ptr = Tcl_GetString(canvas_id_obj);
        let canvas_id = CStr::from_ptr(canvas_id_ptr).to_string_lossy().to_string();
        
        let mut canvas_states = CANVAS_STATES.lock().unwrap();
        if let Some(canvas_state) = canvas_states.get_mut(&canvas_id) {
            canvas_state.shapes.clear();
            TCL_OK as c_int
        } else {
            set_tcl_result_string(interp, "Canvas not found");
            TCL_ERROR as c_int
        }
    }
}

extern "C" fn canvas_render_cmd(
    _client_data: *mut std::ffi::c_void,
    interp: *mut Tcl_Interp,
    objc: c_int,
    objv: *const *mut Tcl_Obj,
) -> c_int {
    unsafe {
        if objc < 2 {
            set_tcl_result_string(interp, "wrong # args: should be \"ratatui::canvas::render canvas_id ?title?\"");
            return TCL_ERROR as c_int;
        }
        
        let canvas_id_obj = *objv.offset(1);
        let canvas_id_ptr = Tcl_GetString(canvas_id_obj);
        let canvas_id = CStr::from_ptr(canvas_id_ptr).to_string_lossy().to_string();
        
        let title = if objc >= 3 {
            let title_obj = *objv.offset(2);
            let title_ptr = Tcl_GetString(title_obj);
            CStr::from_ptr(title_ptr).to_string_lossy().to_string()
        } else {
            "Canvas".to_string()
        };
        
        let canvas_states = CANVAS_STATES.lock().unwrap();
        let canvas_state = match canvas_states.get(&canvas_id) {
            Some(state) => state.clone(),
            None => {
                set_tcl_result_string(interp, "Canvas not found");
                return TCL_ERROR as c_int;
            }
        };
        drop(canvas_states);
        
        let mut terminal_guard = TERMINAL.lock().unwrap();
        if let Some(ref mut terminal) = *terminal_guard {
            if terminal.draw(|f| {
                let size = f.size();
                
                let canvas = Canvas::default()
                    .block(Block::default().borders(Borders::ALL).title(title.as_str()))
                    .x_bounds(canvas_state.x_bounds)
                    .y_bounds(canvas_state.y_bounds)
                    .paint(|ctx| {
                        for shape in &canvas_state.shapes {
                            match shape {
                                CanvasShape::Line { x1, y1, x2, y2, color } => {
                                    ctx.draw(&canvas::Line {
                                        x1: *x1,
                                        y1: *y1,
                                        x2: *x2,
                                        y2: *y2,
                                        color: *color,
                                    });
                                }
                                CanvasShape::Rectangle { x, y, width, height, color } => {
                                    ctx.draw(&canvas::Rectangle {
                                        x: *x,
                                        y: *y,
                                        width: *width,
                                        height: *height,
                                        color: *color,
                                    });
                                }
                                CanvasShape::Circle { x, y, radius, color } => {
                                    ctx.draw(&canvas::Circle {
                                        x: *x,
                                        y: *y,
                                        radius: *radius,
                                        color: *color,
                                    });
                                }
                                CanvasShape::Points { points, color } => {
                                    ctx.draw(&canvas::Points {
                                        coords: points.as_slice(),
                                        color: *color,
                                    });
                                }
                            }
                        }
                    });
                
                f.render_widget(canvas, size);
            }).is_err() {
                set_tcl_result_string(interp, "Failed to draw canvas");
                return TCL_ERROR as c_int;
            }
            TCL_OK as c_int
        } else {
            set_tcl_result_string(interp, "Terminal not initialized");
            TCL_ERROR as c_int
        }
    }
}

unsafe fn set_tcl_result_string(interp: *mut Tcl_Interp, s: &str) {
    // Create a vector to hold the string + null terminator
    let mut bytes = s.as_bytes().to_vec();
    bytes.push(0);
    
    // Create Tcl object directly from bytes
    // Tcl_NewStringObj copies the data, so bytes can be dropped
    let obj = Tcl_NewStringObj(bytes.as_ptr() as *const c_char, s.len() as c_int);
    Tcl_SetObjResult(interp, obj);
}

