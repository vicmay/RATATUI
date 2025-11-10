#!/usr/bin/env tclsh
# -*- coding: utf-8 -*-

fconfigure stdout -encoding utf-8

load ./libratatuitcl.so

ratatui::init

set items [list "🍎 Apple" "🍌 Banana" "🍒 Cherry"]

ratatui::list::state::create "test"
ratatui::list::state::select "test" 0
ratatui::list::stateful $items "test" "Emoji Test"

after 3000

ratatui::cleanup
