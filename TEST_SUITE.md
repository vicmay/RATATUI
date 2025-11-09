# Ratatui TCL Test Suite

## Automated Tests

### Basic Functionality Test
```bash
tclsh test_working.tcl
```

**Tests:**
- ✓ poll_key with timeout (no input)
- ✓ Drawing and clearing
- ✓ Multiple poll_key calls

**Expected Output:**
```
=== Keyboard Input Test ===

Test 1: poll_key with 100ms timeout (no input expected)
✓ PASS: Returned empty string on timeout

Test 2: Drawing test
✓ PASS: Drawing works

Test 3: Multiple poll_key calls
  Poll 0: empty (timeout) ✓
  Poll 1: empty (timeout) ✓
  Poll 2: empty (timeout) ✓
  Poll 3: empty (timeout) ✓
  Poll 4: empty (timeout) ✓

=== All Tests Complete ===
```

## Interactive Tests

### Keyboard Input Test
```bash
tclsh examples/debug_key_test.tcl
```

**Instructions:**
1. Script will enter full-screen mode
2. Press various keys to test detection
3. Each key press will display:
   - Key string
   - Key length
   - Hex bytes
4. Press 'q' to quit

**What to Test:**
- Regular keys: a-z, A-Z, 0-9
- Special keys: Enter, Backspace, Tab, Esc
- Arrow keys: Up, Down, Left, Right
- Function keys: F1-F12
- Modifiers: Ctrl+C, Ctrl+letter combinations

### Simple Interactive Test
```bash
tclsh examples/simple_interactive_test.tcl
```

**Instructions:**
1. Script waits 5 seconds for a single key press
2. Press any key
3. Script displays the key and exits

## Example Scripts

### Bar Chart Example
```bash
tclsh examples/barchart_example.tcl
```
Displays a bar chart with sample data.

### Block Example
```bash
tclsh examples/block_example.tcl
```
Displays a simple bordered block.

### Comprehensive Demo
```bash
tclsh examples/comprehensive_demo.tcl
```
Shows multiple widgets in action.

## Building and Testing

### Clean Build
```bash
make clean && make
```

### Run All Tests
```bash
# Automated tests
tclsh test_working.tcl

# Interactive test (requires user input)
tclsh examples/debug_key_test.tcl
```

## Known Working Features

### ✅ Terminal Management
- `ratatui::init` - Initialize terminal
- `ratatui::cleanup` - Restore terminal
- `ratatui::clear` - Clear screen

### ✅ Keyboard Input
- `ratatui::poll_key <timeout_ms>` - Poll for key with timeout
- `ratatui::read_key` - Block until key pressed
- `ratatui::wait_key` - Wait for key (alias for read_key)

### ✅ Drawing Widgets
- `ratatui::paragraph <text> <title> <alignment>`
- `ratatui::block <title> <borders>`
- `ratatui::list <items> <title>`
- `ratatui::table <rows> <title>`
- `ratatui::gauge <ratio> <label>`
- `ratatui::barchart <data> <title>`
- `ratatui::sparkline <data> <title>`
- `ratatui::tabs <titles> <selected>`
- `ratatui::scrollbar <orientation> <content_length> <viewport_start> <viewport_length>`

### ✅ Layout
- `ratatui::layout <direction> <constraints>`

## Troubleshooting

### Terminal Not Restored
If the terminal gets stuck in raw mode:
```bash
reset
```

### No Key Detection
- Ensure terminal is in focus
- Try pressing keys slowly
- Check that stdin is not redirected

### Alternate Screen Issues
- Always call `ratatui::cleanup` before exit
- Use `Ctrl+C` to force exit if needed
- Run `reset` to restore terminal

## Performance Notes

- `poll_key` blocks the TCL interpreter during timeout
- Recommended timeout: 50-500ms for responsive UIs
- Use `poll_key 0` for non-blocking check
- Drawing operations are fast and efficient

## Architecture

### Event Loop
The current implementation uses a **blocking model**:
- `poll_key` blocks the TCL interpreter
- Crossterm reads directly from stdin
- No integration with TCL's event loop

### Future Improvements
- Non-blocking event handling via `Tcl_CreateFileHandler`
- Async event processing
- Better integration with TCL's event system
