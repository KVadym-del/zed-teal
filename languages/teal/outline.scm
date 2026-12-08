(function_statement
	["local" "global"]? @context
	"function" @context
	name: (_) @name) @item

(record_declaration
	["local" "global"]? @context
	"record" @context
	name: (identifier) @name) @item

(interface_declaration
	["local" "global"]? @context
	"interface" @context
	name: (identifier) @name) @item

(enum_declaration
	["local" "global"]? @context
	"enum" @context
	name: (identifier) @name) @item

(type_declaration
	["local" "global"]? @context
	"type" @context
	name: (identifier) @name) @item

(typedef
	"type" @context
	name: (identifier) @name) @item

(field
	key: (identifier) @name) @item
