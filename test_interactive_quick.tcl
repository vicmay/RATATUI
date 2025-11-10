#!/usr/bin/env tclsh
# Quick test of interactive features - simulates key presses

load ./libratatuitcl.so

ratatui::init

set items [list "🍎 Apple" "🍌 Banana" "🍒 Cherry" "🥝 Kiwi"]
ratatui::list::state::create "interactive"

puts "Simulating interactive navigation..."
puts ""

# Simulate moving down through the list
for {set i 0} {$i < 4} {incr i} {
    ratatui::list::state::select "interactive" $i
    ratatui::style::create "sel" "black" "cyan" "bold"
    ratatui::list::stateful $items "interactive" "Use ↑↓ to navigate (simulated position: $i)" "sel"
    after 800
}

# Simulate moving back up
for {set i 2} {$i >= 0} {incr i -1} {
    ratatui::list::state::select "interactive" $i
    ratatui::list::stateful $items "interactive" "Moving back up (simulated position: $i)" "sel"
    after 800
}

ratatui::cleanup

puts ""
puts "✓ Interactive simulation complete!"
puts ""
puts "The real interactive example (interactive_list_example.tcl) responds to:"
puts "  ↑ / ↓  - Move selection"
puts "  Enter  - Select item"
puts "  Q      - Quit"
puts ""
puts "Try it: tclsh examples/interactive_list_example.tcl"
