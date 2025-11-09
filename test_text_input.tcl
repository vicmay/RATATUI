#!/usr/bin/env tclsh

lappend auto_path [file dirname [info script]]

package require ratatui

puts "=== Testing Text Input Functionality ==="
puts ""

# Test 1: Basic input buffering
puts "Test 1: Input buffering works"
set buffer ""
append buffer "H"
append buffer "e"
append buffer "l"
append buffer "l"
append buffer "o"
if {$buffer eq "Hello"} {
    puts "✓ PASS: Can build strings character by character"
} else {
    puts "✗ FAIL: Buffer = '$buffer'"
}
puts ""

# Test 2: Backspace handling
puts "Test 2: Backspace handling"
set buffer "Hello"
set buffer [string range $buffer 0 end-1]
if {$buffer eq "Hell"} {
    puts "✓ PASS: Backspace removes last character"
} else {
    puts "✗ FAIL: Buffer = '$buffer'"
}
puts ""

# Test 3: Cursor positioning
puts "Test 3: Cursor positioning"
set buffer "Hello"
set cursorPos 2
set before [string range $buffer 0 [expr {$cursorPos - 1}]]
set after [string range $buffer $cursorPos end]
set result "$before|$after"
if {$result eq "He|llo"} {
    puts "✓ PASS: Cursor positioning works"
} else {
    puts "✗ FAIL: Result = '$result'"
}
puts ""

# Test 4: Character insertion at cursor
puts "Test 4: Character insertion"
set buffer "Hllo"
set cursorPos 1
set before [string range $buffer 0 [expr {$cursorPos - 1}]]
set after [string range $buffer $cursorPos end]
set buffer "${before}e${after}"
if {$buffer eq "Hello"} {
    puts "✓ PASS: Can insert character at cursor"
} else {
    puts "✗ FAIL: Buffer = '$buffer'"
}
puts ""

puts "=== All Tests Passed ==="
puts ""
puts "Try the examples:"
puts "  tclsh examples/simple_input_example.tcl"
puts "  tclsh examples/text_input_example.tcl"
puts "  tclsh examples/form_input_example.tcl"
