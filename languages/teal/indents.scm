; Blocks closed by `end` (or `until`): indent the body, dedent the closer.
[
	(do_statement)
	(numeric_for_statement)
	(generic_for_statement)
	(while_statement)
	(if_statement)
	(function_statement)
	(anon_function)
	(record_declaration)
	(interface_declaration)
	(enum_declaration)
	(anon_record)
	(anon_interface)
] @indent

(_ "end" @end)
(function_body "end" @end)
(record_body "end" @end)
(interface_body "end" @end)
(enum_body "end" @end)
(repeat_statement "until" @end) @indent

(_ "(" ")" @end) @indent
(_ "[" "]" @end) @indent
(_ "{" "}" @end) @indent
