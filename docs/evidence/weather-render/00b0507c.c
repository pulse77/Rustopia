/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Maw::Render(CL_Vec2<float>, float) */

void Background_Maw::Render(float param_1,long param_2)

{
  long lVar1;
  long lVar2;
  float fVar3;
  CL_Rectf aCStack_90 [16];
  float local_80;
  float fStack_7c;
  float local_74;
  float local_6c;
  float local_68;
  float local_60;
  long local_58;

  lVar1 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  fVar3 = *(float *)(param_2 + 0x20);
  if (*(float *)(param_2 + 0x20) <= *(float *)(param_2 + 0x24)) {
    fVar3 = *(float *)(param_2 + 0x24);
  }
  fVar3 = fVar3 * 0.001953125 * 1.25;
  if (param_1 < 0.2) {
    *(undefined4 *)(param_2 + 0xa0) = 0;
  }
  GetScreenRect();
  GetScreenRect();
  local_80 = fVar3;
  fStack_7c = fVar3;
  Surface::BlitScaled((local_68 + local_60) * 0.5,(local_74 + local_6c) * 0.5,
                      *(undefined4 *)(param_2 + 0xa0),param_2 + 0xa8,&local_80,1,0xffffffff,0);
  if (0 < (int)(*(float *)(param_2 + 0x1c) * 255.0)) {
    GetScreenRect();
    DrawFilledRect(aCStack_90,(int)(*(float *)(param_2 + 0x1c) * 255.0) - 0x100);
    lVar2 = GetBaseApp();
    *(float *)(param_2 + 0x1c) =
         *(float *)(param_2 + 0x1c) + (float)*(int *)(lVar2 + 0x308) / -1000.0;
  }
  if (lVar1 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
