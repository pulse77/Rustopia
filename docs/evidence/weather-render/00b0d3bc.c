/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Customizable::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Customizable::Render(float param_1,Background_Customizable *this,undefined4 *param_3)

{
  long lVar1;
  long lVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  long lVar5;
  long lVar6;
  CL_Rectf aCStack_90 [16];
  CL_Rectf aCStack_80 [16];
  undefined4 local_70;
  undefined4 uStack_6c;
  long local_68;

  lVar1 = ___stack_chk_guard;
  local_68 = ___stack_chk_guard;
  GetScreenRect();
                    /* catch() { ... } // from try @ 00b0cac4 with catch @ 00b0d404 */
  DrawFilledRect(aCStack_80,*(uint *)(this + 0x268));
  if (0.1 < param_1) {
    uVar3 = *param_3;
    uVar4 = param_3[1];
    lVar2 = *(long *)(this + 0x220);
    if (0 < (int)((ulong)(*(long *)(this + 0x228) - lVar2) >> 3) * -0x1ecc07b3) {
      lVar5 = 0;
      lVar6 = 0;
      do {
        local_70 = uVar3;
        uStack_6c = uVar4;
        RenderObject::Render((RenderObject *)(lVar2 + lVar5),&local_70);
        lVar2 = *(long *)(this + 0x220);
                    /* catch() { ... } // from try @ 00b0cad4 with catch @ 00b0d464 */
        lVar6 = lVar6 + 1;
        lVar5 = lVar5 + 0x428;
                    /* catch() { ... } // from try @ 00b0cae4 with catch @ 00b0d46c */
      } while (lVar6 < (int)((ulong)(*(long *)(this + 0x228) - lVar2) >> 3) * -0x1ecc07b3);
      uVar3 = *param_3;
      uVar4 = param_3[1];
    }
    lVar2 = *(long *)(this + 0x238);
                    /* catch() { ... } // from try @ 00b0cb24 with catch @ 00b0d494 */
                    /* catch() { ... } // from try @ 00b0cb2c with catch @ 00b0d49c */
    if (0 < (int)((ulong)(*(long *)(this + 0x240) - lVar2) >> 3) * -0x1ecc07b3) {
      lVar5 = 0;
      lVar6 = 0;
      do {
        local_70 = uVar3;
        uStack_6c = uVar4;
        RenderObject::Render((RenderObject *)(lVar2 + lVar5),&local_70);
        lVar2 = *(long *)(this + 0x238);
        lVar6 = lVar6 + 1;
        lVar5 = lVar5 + 0x428;
      } while (lVar6 < (int)((ulong)(*(long *)(this + 0x240) - lVar2) >> 3) * -0x1ecc07b3);
    }
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_90,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar2 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar2 + 0x308) / -1000.0;
    }
  }
  if (lVar1 == local_68) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
