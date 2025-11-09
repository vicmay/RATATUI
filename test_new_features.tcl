#!/usr/bin/env tclsh

lappend auto_path [file dirname [info script]]

package require ratatui

puts "=== Testing New Features ==="
puts ""

# Test 1: LineGauge
puts "Test 1: LineGauge widget"
ratatui::init
ratatui::linegauge 0.5 "50%" "LineGauge Test"
ratatui::cleanup
puts "✓ PASS: LineGauge renders"
puts ""

# Test 2: LineGauge without title
puts "Test 2: LineGauge without title"
ratatui::init
ratatui::linegauge 0.75 "75% Complete"
ratatui::cleanup
puts "✓ PASS: LineGauge without title works"
puts ""

# Test 3: Custom borders - top|bottom
puts "Test 3: Custom borders (top|bottom)"
ratatui::init
ratatui::block "Top and Bottom" "top|bottom"
ratatui::cleanup
puts "✓ PASS: Top and bottom borders work"
puts ""

# Test 4: Custom borders - left|right
puts "Test 4: Custom borders (left|right)"
ratatui::init
ratatui::block "Left and Right" "left|right"
ratatui::cleanup
puts "✓ PASS: Left and right borders work"
puts ""

# Test 5: Custom borders - single side
puts "Test 5: Custom borders (top only)"
ratatui::init
ratatui::block "Top Only" "top"
ratatui::cleanup
puts "✓ PASS: Single border side works"
puts ""

# Test 6: Custom borders - three sides
puts "Test 6: Custom borders (top|left|right)"
ratatui::init
ratatui::block "Three Sides" "top|left|right"
ratatui::cleanup
puts "✓ PASS: Three border sides work"
puts ""

# Test 7: Custom borders - none
puts "Test 7: Custom borders (none)"
ratatui::init
ratatui::block "No Borders" "none"
ratatui::cleanup
puts "✓ PASS: No borders work"
puts ""

# Test 8: Custom borders - all (default)
puts "Test 8: Custom borders (all)"
ratatui::init
ratatui::block "All Borders" "all"
ratatui::cleanup
puts "✓ PASS: All borders work"
puts ""

puts "=== All Tests Passed ==="
puts ""
puts "New features working:"
puts "  ✓ LineGauge widget"
puts "  ✓ Custom border combinations"
puts ""
puts "Try the examples:"
puts "  tclsh examples/linegauge_example.tcl"
puts "  tclsh examples/custom_borders_example.tcl"
