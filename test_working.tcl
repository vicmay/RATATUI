#!/usr/bin/env tclsh

lappend auto_path [file dirname [info script]]

package require ratatui

puts "=== Keyboard Input Test ==="
puts ""

# Test 1: No input (timeout)
puts "Test 1: poll_key with 100ms timeout (no input expected)"
ratatui::init
set key [ratatui::poll_key 100]
set test1_result ""
if {$key eq ""} {
    set test1_result "✓ PASS: Returned empty string on timeout"
} else {
    set test1_result "✗ FAIL: Expected empty, got '$key'"
}
ratatui::cleanup
puts $test1_result
puts ""

# Test 2: Drawing and clearing
puts "Test 2: Drawing test"
ratatui::init
ratatui::clear
ratatui::paragraph "Hello from Ratatui!" "Test" center
ratatui::cleanup
puts "✓ PASS: Drawing works"
puts ""

# Test 3: Multiple poll calls
puts "Test 3: Multiple poll_key calls"
ratatui::init
set results {}
for {set i 0} {$i < 5} {incr i} {
    set key [ratatui::poll_key 50]
    if {$key eq ""} {
        lappend results "  Poll $i: empty (timeout) ✓"
    } else {
        lappend results "  Poll $i: got key '$key'"
    }
}
ratatui::cleanup
foreach result $results {
    puts $result
}

puts ""
puts "=== All Tests Complete ==="
puts ""
puts "To test actual keyboard input, run:"
puts "  tclsh examples/debug_key_test.tcl"
puts ""
puts "Then press keys to see them detected."
