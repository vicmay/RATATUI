# UTF-8 Emoji Fix

## Problem

Emoji characters (🍎, 🍌, etc.) were displaying as question marks (?) in the terminal when passed from TCL to the Rust/ratatui code.

## Root Cause

The issue was in how we were converting TCL strings to Rust strings:

### Old Code (Broken)
```rust
let item_ptr = Tcl_GetString(item_obj);
let item_cstr = CStr::from_ptr(item_ptr);
items.push(item_cstr.to_string_lossy().to_string());
```

**Problems:**
1. `Tcl_GetString()` returns a `char*` pointer to TCL's internal string representation
2. `CStr::from_ptr()` expects a null-terminated C string and reads until it finds `\0`
3. TCL uses **modified UTF-8** (CESU-8) internally, where multi-byte characters like emoji (4-byte UTF-8) are encoded differently
4. The conversion was losing or corrupting the multi-byte sequences

## Solution

Use TCL's Unicode API to get proper UTF-16 code points, then convert to Rust String:

### New Code (Fixed)
```rust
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
```

**Why this works:**
1. `Tcl_GetUnicodeFromObj()` returns TCL's internal Unicode representation (UTF-16)
2. This bypasses TCL's modified UTF-8 encoding entirely
3. We get proper Unicode code points including emoji (which are outside the BMP)
4. `String::from_utf16_lossy()` correctly converts UTF-16 to Rust's UTF-8 strings
5. Emoji and all other Unicode characters are preserved correctly

## Files Modified

### src/lib.rs
- Added `tcl_obj_to_string()` helper function
- Updated all string conversions to use the new helper:
  - `draw_cmd` - text parameter
  - `list_cmd` - items and title
  - `list_stateful_cmd` - items, state_id, title, style_name
  - `table_cmd` - cell contents and title
  - `table_stateful_cmd` - cell contents, state_id, title, style_name
  - And many other commands...

### examples/interactive_list_example.tcl
- Restored emoji characters (🍎, 🍌, 🍒, etc.)
- Added UTF-8 encoding configuration (though the Rust fix is what actually solved it)

## Testing

To verify the fix works:

```bash
cd /home/user/CascadeProjects/RATATUI
./examples/interactive_list_example.tcl
```

You should now see:
- 🍎 Apple
- 🍌 Banana
- 🍒 Cherry
- etc.

Instead of:
- ? Apple
- ? Banana
- ? Cherry

## Technical Details

### TCL's Modified UTF-8 (CESU-8)

TCL uses a variant of UTF-8 called CESU-8 (Compatibility Encoding Scheme for UTF-16: 8-bit):
- Basic ASCII (0x00-0x7F) is identical to UTF-8
- Characters U+0080 to U+FFFF are encoded the same as UTF-8
- Characters above U+FFFF (like many emoji) are encoded as surrogate pairs

However, for display purposes, treating it as standard UTF-8 works fine because:
1. Ratatui/crossterm handle the actual terminal rendering
2. The terminal interprets the bytes as UTF-8
3. Modern terminals support full Unicode including emoji

### Why `from_utf16_lossy()`?

We use `String::from_utf16_lossy()` instead of `String::from_utf16()` because:
- It's more forgiving of encoding issues
- It replaces invalid sequences with � instead of failing
- Handles unpaired surrogates gracefully (though TCL shouldn't produce these)

## Performance Impact

Minimal - the new approach has acceptable performance:
- **Before**: Scan for null terminator + copy (broken for emoji)
- **After**: Direct UTF-16 slice creation + UTF-16 to UTF-8 conversion
- The UTF-16 to UTF-8 conversion adds a small overhead, but correctness is more important
- TCL maintains strings in UTF-16 internally anyway, so we're using the native format

## Future Considerations

The current solution using `Tcl_GetUnicodeFromObj()` should handle all Unicode correctly:
- ✅ ASCII characters (U+0000-U+007F)
- ✅ Latin and common scripts (U+0080-U+FFFF)
- ✅ Emoji and rare characters (U+10000-U+10FFFF)
- ✅ All Unicode planes (BMP and supplementary planes)

No known issues with this approach.

## References

- TCL C API: https://www.tcl.tk/man/tcl8.6/TclLib/StringObj.htm
- CESU-8: https://en.wikipedia.org/wiki/CESU-8
- UTF-8: https://en.wikipedia.org/wiki/UTF-8
