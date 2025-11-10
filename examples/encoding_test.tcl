#!/usr/bin/env tclsh
# -*- coding: utf-8 -*-

# Encoding Test - Compare ASCII vs Unicode display

# Ensure proper UTF-8 encoding
fconfigure stdout -encoding utf-8
fconfigure stderr -encoding utf-8

# Load the ratatui package
load ./libratatuitcl.so

# Initialize terminal
ratatui::init

# Test 1: ASCII characters (should always work)
set ascii_items [list \
    "* Apple" \
    "* Banana" \
    "* Cherry" \
]

ratatui::list::state::create "ascii"
ratatui::list::state::select "ascii" 0
ratatui::list::stateful $ascii_items "ascii" "ASCII Test (should work)"
after 2000

# Test 2: Simple Unicode (Latin-1 range)
set unicode_items [list \
    "© Copyright" \
    "® Registered" \
    "™ Trademark" \
]

ratatui::list::state::create "unicode"
ratatui::list::state::select "unicode" 0
ratatui::list::stateful $unicode_items "unicode" "Unicode Test (Latin-1)"
after 2000

# Test 3: Box drawing characters (should work in most terminals)
set box_items [list \
    "├─ Item 1" \
    "├─ Item 2" \
    "└─ Item 3" \
]

ratatui::list::state::create "box"
ratatui::list::state::select "box" 0
ratatui::list::stateful $box_items "box" "Box Drawing Test"
after 2000

# Test 4: Emoji (may not work due to TCL CESU-8)
set emoji_items [list \
    "🍎 Apple" \
    "🍌 Banana" \
    "🍒 Cherry" \
]

ratatui::list::state::create "emoji"
ratatui::list::state::select "emoji" 0
ratatui::list::stateful $emoji_items "emoji" "Emoji Test (may show as ?)"
after 2000

# Cleanup
ratatui::cleanup

puts "\nEncoding test complete!"
puts "If emoji showed as question marks, use ASCII alternatives."
