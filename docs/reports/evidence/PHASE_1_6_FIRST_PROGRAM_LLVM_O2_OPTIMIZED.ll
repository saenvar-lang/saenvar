; ModuleID = 'saenvar.core.module'
source_filename = "saenvar.core.module"
target datalayout = "e-m:w-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-pc-windows-msvc"

; Function Attrs: mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: write)
define noundef i32 @__saenvar_fn_0000000000000002(ptr writeonly captures(none) initializes((0, 4)) %0) local_unnamed_addr #0 {
bb0:
  store i32 42, ptr %0, align 4
  ret i32 0
}

attributes #0 = { mustprogress nofree norecurse nosync nounwind willreturn memory(argmem: write) }
