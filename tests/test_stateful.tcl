#!/usr/bin/env tclsh
# Test stateful widgets - verify state persistence

load ./libratatuitcl.so

ratatui::init

set items [list "🍎 Apple" "🍌 Banana" "🍒 Cherry" "🥝 Kiwi" "🍇 Grapes"]

# Create a state
ratatui::list::state::create "test_state"

puts "Testing stateful list widget..."
puts "The selection should move through items 0, 1, 2, then back to 1"
puts ""

# Test 1: Select item 0
ratatui::list::state::select "test_state" 0
ratatui::list::stateful $items "test_state" "Selected: Item 0 (Apple)"
after 1500

# Test 2: Select item 1
ratatui::list::state::select "test_state" 1
ratatui::list::stateful $items "test_state" "Selected: Item 1 (Banana)"
after 1500

# Test 3: Select item 2
ratatui::list::state::select "test_state" 2
ratatui::list::stateful $items "test_state" "Selected: Item 2 (Cherry)"
after 1500

# Test 4: Go back to item 1
ratatui::list::state::select "test_state" 1
ratatui::list::stateful $items "test_state" "Selected: Item 1 (Banana) - BACK!"
after 1500

# Test 5: Multiple states at once
ratatui::list::state::create "state_a"
ratatui::list::state::create "state_b"

ratatui::list::state::select "state_a" 0
ratatui::list::state::select "state_b" 4

puts "Testing multiple independent states..."
puts "State A should select Apple (0), State B should select Grapes (4)"
puts ""

ratatui::list::stateful $items "state_a" "State A: Selected Apple (0)"
after 1500

ratatui::list::stateful $items "state_b" "State B: Selected Grapes (4)"
after 1500

# Verify states are independent
ratatui::list::stateful $items "state_a" "State A still has Apple (0)"
after 1500

ratatui::cleanup

puts ""
puts "✓ Stateful widget test complete!"
puts ""
puts "What you should have seen:"
puts "1. Selection moved from Apple -> Banana -> Cherry -> back to Banana"
puts "2. Two independent states (A and B) with different selections"
puts "3. State A kept its selection even after rendering State B"
puts ""
puts "If the > symbol moved correctly and states were independent, it works!"
