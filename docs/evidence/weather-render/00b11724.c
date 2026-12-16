
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Blocks::RenderForeground(CL_Vec2<float>, float) */

void Background_Blocks::RenderForeground(long param_1)

{
  long lVar1;
  long lVar2;
  CL_Rectf aCStack_48 [16];
  long local_38;
  
  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b10d78 with catch @ 00b11728 */
                    /* catch() { ... } // from try @ 00b10d88 with catch @ 00b11730 */
  local_38 = ___stack_chk_guard;
  if (0 < (int)(*(float *)(param_1 + 0x1c) * 255.0)) {
    GetScreenRect();
                    /* catch() { ... } // from try @ 00b10e20 with catch @ 00b11778 */
                    /* catch() { ... } // from try @ 00b10e34 with catch @ 00b11780 */
    DrawFilledRect(aCStack_48,(int)(*(float *)(param_1 + 0x1c) * 255.0) - 0x100);
                    /* catch() { ... } // from try @ 00b10e44 with catch @ 00b11788 */
    lVar2 = GetBaseApp();
    *(float *)(param_1 + 0x1c) =
         *(float *)(param_1 + 0x1c) + (float)*(int *)(lVar2 + 0x308) / -1000.0;
  }
  if (lVar1 == local_38) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

