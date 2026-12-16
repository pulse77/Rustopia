/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Warp::Render(CL_Vec2<float>, float) */

void Background_Warp::Render(float param_1,long param_2)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  long lVar4;
  int iVar5;
  long lVar6;
  CL_Rectf aCStack_90 [16];
  undefined8 local_80;
  int local_78;
  int local_74;
  CL_Rectf aCStack_70 [16];
  float local_60;
  float fStack_5c;
  long local_58;

  lVar4 = ___stack_chk_guard;
                    /* catch() { ... } // from try @ 00b1ba70 with catch @ 00b1c414 */
  local_58 = ___stack_chk_guard;
  local_60 = *(float *)(param_2 + 0x20) * 0.03125;
  fStack_5c = *(float *)(param_2 + 0x24) * 0.03125;
  Surface::BlitScaled(0,0,0,param_2 + 0x110,&local_60,0,0xffffffff,0);
  if (param_1 <= 0.1) {
    GetScreenRect();
    DrawFilledRect(aCStack_70,0x3f0901ff);
  }
  else {
    iVar5 = (int)(param_1 * 200.0);
    if (0 < iVar5) {
      lVar6 = 0;
      do {
        piVar1 = (int *)(*(long *)(param_2 + 0x170) + lVar6);
        local_78 = piVar1[5];
        iVar3 = *piVar1;
        local_74 = piVar1[5];
        iVar2 = iVar3 + 3;
        if (-1 < iVar3) {
          iVar2 = iVar3;
        }
        local_80 = 0;
        SurfaceAnim::BlitRotatedAnim
                  (piVar1[1],piVar1[2],piVar1[4],param_2 + 0xa0,iVar3 % 4,iVar2 >> 2,&local_78,1,
                   piVar1[7],&local_80,0,0,0);
        lVar6 = lVar6 + 0x20;
        iVar5 = iVar5 + -1;
      } while (iVar5 != 0);
    }
    if (0 < (int)(*(float *)(param_2 + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_90,(int)(*(float *)(param_2 + 0x1c) * 255.0) - 0x100);
      lVar6 = GetBaseApp();
      *(float *)(param_2 + 0x1c) =
           *(float *)(param_2 + 0x1c) + (float)*(int *)(lVar6 + 0x308) / -1000.0;
    }
  }
  if (lVar4 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
