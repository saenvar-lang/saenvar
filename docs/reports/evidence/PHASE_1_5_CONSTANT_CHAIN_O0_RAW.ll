; ModuleID = 'saenvar.core.module'
source_filename = "saenvar.core.module"
target datalayout = "e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-windows-msvc"

@__saenvar_const_0000000000000000 = private constant i32 20
@__saenvar_const_0000000000000001 = private constant i32 42

define i32 @__saenvar_fn_0000000000000002(ptr %0) {
bb0:
  store i32 42, ptr %0, align 4
  ret i32 0
}
