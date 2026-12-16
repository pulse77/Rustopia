
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Surgery::DrawSkyline(CL_Vec2<float>) */

void __thiscall Background_Surgery::DrawSkyline(Background_Surgery *this,float *param_2)

{
  long lVar1;
  float local_30;
  float fStack_2c;
  long local_28;
  
  lVar1 = ___stack_chk_guard;
  local_28 = ___stack_chk_guard;
  local_30 = (*(float *)(this + 0x20) * 0.5) / (float)*(int *)(*(long *)(this + 0xb8) + 0x88);
  fStack_2c = local_30;
  Surface::BlitScaled(*(float *)(this + 0x20) * 0.5 +
                      (float)(int)(*param_2 * 0.001 * *(float *)(this + 0x28)),0,0,
                      *(long *)(this + 0xb8) + 0x60,&local_30,5,0xffffffff,0);
  if (lVar1 == local_28) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

