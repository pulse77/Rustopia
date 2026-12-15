/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Desert::Render(CL_Vec2<float>, float) */

void __thiscall Background_Desert::Render(float param_1,Background_Desert *this,undefined4 *param_3)

{
  long lVar1;
  long lVar2;
  float fVar3;
  float fVar4;
  CL_Rectf aCStack_90 [16];
  undefined4 local_80;
  undefined4 local_7c;
  undefined4 local_78;
  undefined4 local_74;
  undefined8 local_70;
  float local_68;
  float fStack_64;
  float local_60;
  float fStack_5c;
  CL_Rectf aCStack_58 [16];
  long local_48;

  lVar1 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  GetScreenRect();
  DrawFilledRect(aCStack_58,0xb92117ff);
  local_60 = *(float *)(this + 0x20) * 0.03125;
  fStack_5c = *(float *)(this + 0x24) / 48.0;
  Surface::BlitScaled(0,0,0,this + 0x110,&local_60,0,0xffffffff,0);
  if (0.1 < param_1) {
    fVar3 = *(float *)(this + 0x28);
    fVar4 = (float)SinPulseByMS(4000);
                    /* WARNING: Load size is inaccurate */
    local_68 = fVar3 * 3.0 + fVar4 * 0.1;
    local_70 = 0;
    fStack_64 = local_68;
    SurfaceAnim::BlitScaledAnim
              (*(SurfaceAnim **)(this + 0x20),*(float *)(this + 0x24) * 0.05,0,this + 0xa0,0,0,
               &local_68,1,0x96c8ffc8,&local_70,0,0,0,0);
    local_78 = *param_3;
    local_74 = param_3[1];
    DrawHill(this,0,&local_78);
    local_80 = *param_3;
    local_7c = param_3[1];
    DrawHill(this,1,&local_80);
    if (0 < (int)(*(float *)(this + 0x1c) * 255.0)) {
      GetScreenRect();
      DrawFilledRect(aCStack_90,(int)(*(float *)(this + 0x1c) * 255.0) - 0x100);
      lVar2 = GetBaseApp();
      *(float *)(this + 0x1c) = *(float *)(this + 0x1c) + (float)*(int *)(lVar2 + 0x308) / -1000.0;
    }
  }
  if (lVar1 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
