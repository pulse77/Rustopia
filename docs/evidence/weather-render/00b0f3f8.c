
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Customizable::RenderObject::ApplyParallax(CL_Vec2<float>) */

void __thiscall
Background_Customizable::RenderObject::ApplyParallax(RenderObject *this,float *param_2)

{
  int iVar1;
  long lVar2;
  long lVar3;
  float fVar4;
  float local_50;
  float local_4c;
  long local_48;
  
  lVar2 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  if (((*(ushort *)(this + 0x14) & 0xff) != 0) || (0xff < *(ushort *)(this + 0x14))) {
    if (this[0x424] != (RenderObject)0x0) {
      *(float *)(this + 0x41c) = *param_2;
      fVar4 = param_2[1];
      this[0x424] = (RenderObject)0x0;
      *(float *)(this + 0x420) = fVar4;
    }
    lVar3 = GetBaseApp();
    iVar1 = *(int *)(lVar3 + 0x308);
    local_50 = *(float *)(this + 0x41c) - *param_2;
    local_4c = *(float *)(this + 0x420) - param_2[1];
    fVar4 = (float)CL_Vec2<float>::length((CL_Vec2<float> *)&local_50);
    if (fVar4 <= 100.0) {
      fVar4 = ((float)iVar1 / 1000.0) * *(float *)(this + 0x18);
      local_50 = local_50 * fVar4;
      local_4c = fVar4 * local_4c;
      if ((*(ushort *)(this + 0x14) & 0xff) != 0) {
        *(float *)(this + 0x1c) = local_50;
      }
      if (0xff < *(ushort *)(this + 0x14)) {
        *(float *)(this + 0x20) = local_4c;
      }
    }
    *(float *)(this + 0x41c) = *param_2;
    *(float *)(this + 0x420) = param_2[1];
  }
  if (lVar2 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

