#![cfg(test)]
use super::*;
use crate::test::{test_match_lang, test_replace_lang};

fn test_match(s1: &str, s2: &str) {
  test_match_lang(s1, s2, Ada)
}

fn test_non_match(query: &str, source: &str) {
  use crate::test::test_non_match_lang;
  test_non_match_lang(query, source, Ada);
}

#[test]
fn test_ada_procedure() {
  test_match("procedure $NAME", "procedure Foo is begin null; end Foo;");
}

#[test]
fn test_ada_function() {
  test_match("function $NAME", "function Get_Value return Integer is begin return 42; end Get_Value;");
}

#[test]
fn test_ada_package() {
  test_match("package $NAME", "package My_Package is procedure Do_Something; end My_Package;");
}

#[test]
fn test_ada_package_body() {
  test_match("package body $NAME", "package body My_Package is procedure Do_Something is begin null; end Do_Something; end My_Package;");
}

#[test]
fn test_ada_type() {
  test_match("type $NAME", "type My_Type is record Field: Integer; end record;");
}

#[test]
fn test_ada_subtype() {
  test_match("subtype $NAME", "subtype Positive is Integer range 1 .. Integer'Last;");
}

#[test]
fn test_ada_if_statement() {
  test_match("if $COND then", "if X > 0 then Put_Line(\"Positive\"); end if;");
}

#[test]
fn test_ada_loop() {
  // tree-sitter-ada uses different structure for loop ranges
  test_match("for $VAR", "for I in 1 .. 10 loop Put_Line(Integer'Image(I)); end loop;");
}

#[test]
fn test_ada_case_statement() {
  test_match("case $VAR", "case Choice is when A => Do_A; when B => Do_B; end case;");
}

#[test]
fn test_ada_generic() {
  test_match("generic", "generic Size: Natural; package Generic_Package is end Generic_Package;");
}

#[test]
fn test_ada_task() {
  test_match("task $NAME", "task My_Task is entry Start; end My_Task;");
}

#[test]
fn test_ada_protected() {
  test_match("protected $NAME", "protected Buffer is procedure Put(Item: in Integer); function Get return Integer; end Buffer;");
}

#[test]
fn test_ada_replace_procedure() {
  let ret = test_replace_lang(
    "procedure Old_Name is begin null; end Old_Name;",
    "procedure $OLD",
    "procedure New_Name",
    Ada,
  );
  assert!(ret.contains("procedure New_Name"));
}

#[test]
fn test_ada_non_match() {
  test_non_match("procedure Foo", "procedure Bar is begin null; end Bar;");
}
