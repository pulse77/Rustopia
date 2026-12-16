/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Blank::Render(CL_Vec2<float>, float) */

void Background_Blank::Render(long param_1)

{
  long lVar1;
  int iVar2;
  BaseApp *this;
  CL_Rectf aCStack_58 [16];
  CL_Rectf aCStack_48 [16];
  long local_38;

  lVar1 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b04cb4 with catch @ 00b05468 */
  local_38 = ___stack_chk_guard;
  GetScreenRect();
  DrawFilledRect(aCStack_48,0x141400ff);
                    /* catch() { ... } // from try @ 00b04cd0 with catch @ 00b054a0 */
                    /* catch() { ... } // from try @ 00b04ce4 with catch @ 00b054a8 */
                    /* catch() { ... } // from try @ 00b04cf8 with catch @ 00b054b0 */
  if (0 < (int)(*(float *)(param_1 + 0x1c) * 255.0)) {
                    /* catch() { ... } // from try @ 00b04d10 with catch @ 00b054b8 */
    GetScreenRect();
                    /* catch() { ... } // from try @ 00b04d1c with catch @ 00b054c0 */
                    /* catch() { ... } // from try @ 00b04d30 with catch @ 00b054c8 */
    DrawFilledRect(aCStack_58,(int)(*(float *)(param_1 + 0x1c) * 255.0) - 0x100);
    this = (BaseApp *)GetBaseApp();
    iVar2 = BaseApp::GetDeltaTick(this);
    *(float *)(param_1 + 0x1c) =
         *(float *)(param_1 + 0x1c) - (float)iVar2 / (C_ONE_THOUSAND + DAT_015f908c * -0.5);
  }
  if (lVar1 == local_38) {
                    /* catch() { ... } // from try @ 00b04d6c with catch @ 00b05520 */
                    /* catch() { ... } // from try @ 00b04d80 with catch @ 00b05528 */
    return;
  }
                    /* WARNING: Subroutine does not return */
                    /* catch() { ... } // from try @ 00b04d94 with catch @ 00b05530 */
  __stack_chk_fail();
}
