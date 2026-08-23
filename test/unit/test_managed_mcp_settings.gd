extends "res://addons/gut/test.gd"

var _plugin_script = null


func before_each():
	_plugin_script = load("res://addons/godot_mcp/mcp_server_native.gd")


func after_each():
	_plugin_script = null


func test_managed_server_contract_is_fixed_and_authenticated():
	var settings: Dictionary = _plugin_script.managed_server_settings("test-token-0123456789")
	assert_eq(settings["transport_mode"], "http")
	assert_eq(settings["http_port"], 9080)
	assert_true(settings["auth_enabled"])
	assert_eq(settings["auth_token"], "test-token-0123456789")
	assert_false(settings["allow_remote"])
	assert_true(settings["auto_start"])
