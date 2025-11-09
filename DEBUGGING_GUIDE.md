# Debugging Guide for Space and Ctrl+C Issues

## Issues Reported

1. **Space character not detected** - Can't type complete sentences
2. **Ctrl+C not working** - Can't exit examples

## Root Causes Found

### Issue 1: Ctrl+C Case Mismatch

**Problem:** Rust code was returning `"Ctrl+C"` (uppercase C) but TCL code was checking for `"Ctrl+c"` (lowercase c).

**Location:** `/home/user/CascadeProjects/RATATUI/src/lib.rs` line 1639

**Fixed:** Changed Rust to return `"Ctrl+c"` (lowercase) for consistency.

```rust
// BEFORE (wrong):
return "Ctrl+C".to_string();

// AFTER (correct):
return "Ctrl+c".to_string();
```

### Issue 2: Space Detection Logic

**The logic is CORRECT** - `$key eq " " || [string length $key] == 1` works fine.

**Test Results:**
```
Key: ' '
  Length: 1
  Is space? 1
  Space OR len==1? 1
  Action: ADD_CHAR ✓
```

The space detection code is working as expected!

## Debugging Tools Created

### 1. `examples/debug_keys.tcl`

Shows exactly what key events are being generated:

```bash
tclsh examples/debug_keys.tcl
```

**What it shows:**
- Raw key string
- Key length
- Hex bytes
- Full event details

**Use this to:**
- See what Rust is actually returning
- Verify key names
- Debug any key detection issues

### 2. `examples/simple_input_debug.tcl`

Text input example with full debugging:

```bash
tclsh examples/simple_input_debug.tcl
```

**What it shows:**
- Each key pressed with details
- What action was taken
- Current input buffer
- Debug log of last 5 events

**Use this to:**
- See if keys are being detected
- Verify actions are correct
- Debug input buffering

### 3. `test_key_format.tcl`

Tests the key detection logic:

```bash
tclsh test_key_format.tcl
```

**What it tests:**
- Space detection
- Ctrl+c detection
- Length checks
- Action mapping

### 4. `test_space_detailed.tcl`

Interactive test for space and Ctrl+c:

```bash
tclsh test_space_detailed.tcl
```

Press Space, then Ctrl+C, and it will show exactly what was detected.

## How to Debug

### Step 1: Verify Rust is Returning Correct Keys

```bash
tclsh examples/debug_keys.tcl
```

Press keys and check:
- Space should show: `Key: ' '` with length 1
- Ctrl+C should show: `Key: 'Ctrl+c'` (lowercase c)

### Step 2: Verify TCL Detection Logic

```bash
tclsh test_key_format.tcl
```

Should show:
- Space -> ADD_CHAR ✓
- Ctrl+c -> EXIT ✓

### Step 3: Test Full Input Flow

```bash
tclsh examples/simple_input_debug.tcl
```

Type "Hello World" and watch the debug log:
- Each character should be detected
- Space should be added
- Ctrl+C should exit

## Expected Behavior

### Space Key

**Rust returns:** `" "` (single space character)
**TCL receives:** `" "` (length 1)
**Detection:** `$key eq " "` → TRUE ✓
**Action:** ADD_CHAR

### Ctrl+C

**Rust returns:** `"Ctrl+c"` (lowercase c) - FIXED
**TCL receives:** `"Ctrl+c"` (length 6)
**Detection:** `$key eq "Ctrl+c"` → TRUE ✓
**Action:** EXIT

## Common Issues

### Issue: "Space still not working"

**Check:**
1. Did you rebuild? Run `make`
2. Are you using the updated examples?
3. Run `debug_keys.tcl` to see what's actually returned

### Issue: "Ctrl+C still not working"

**Check:**
1. Rust code returns `"Ctrl+c"` (lowercase)?
2. TCL code checks `$key eq "Ctrl+c"`?
3. Run `debug_keys.tcl` and press Ctrl+C

### Issue: "Getting weird characters"

**Check:**
1. Terminal encoding (should be UTF-8)
2. Run `debug_keys.tcl` to see hex bytes
3. Check if non-ASCII characters

## Testing Checklist

After making changes, test:

- [ ] `make` - Rebuild successfully
- [ ] `tclsh test_key_format.tcl` - Logic tests pass
- [ ] `tclsh examples/debug_keys.tcl` - Press Space, see `' '`
- [ ] `tclsh examples/debug_keys.tcl` - Press Ctrl+C, see `'Ctrl+c'`
- [ ] `tclsh examples/simple_input_debug.tcl` - Type "Hello World"
- [ ] `tclsh examples/simple_input_example.tcl` - Full functionality

## Summary

### What Was Fixed

1. ✅ Rust now returns `"Ctrl+c"` (lowercase) instead of `"Ctrl+C"`
2. ✅ Space detection logic is correct: `$key eq " " || [string length $key] == 1`
3. ✅ All examples updated with correct checks
4. ✅ Debugging tools created

### What Should Work Now

- ✅ Typing complete sentences with spaces
- ✅ Exiting with Ctrl+C
- ✅ All text input examples functional

### If Still Not Working

1. Run `make` to rebuild
2. Run `examples/debug_keys.tcl` to see actual key events
3. Check the output - does it match expected behavior?
4. If not, there may be a terminal or system-specific issue

## Files Changed

- `src/lib.rs` - Fixed Ctrl+C to return lowercase
- `examples/simple_input_example.tcl` - Added space check
- `examples/text_input_example.tcl` - Added space check
- `examples/form_input_example.tcl` - Added space check
- `examples/debug_keys.tcl` - NEW debugging tool
- `examples/simple_input_debug.tcl` - NEW debugging version
- `test_key_format.tcl` - NEW logic test
- `test_space_detailed.tcl` - NEW interactive test

## Next Steps

1. **Rebuild:** `make`
2. **Test:** `tclsh examples/debug_keys.tcl`
3. **Verify:** Press Space and Ctrl+C
4. **Use:** Try the actual examples

If everything shows correctly in `debug_keys.tcl`, the examples should work!
