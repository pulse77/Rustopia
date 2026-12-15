/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Volcano::Render(CL_Vec2<float>, float) */

void __thiscall
Background_Volcano::Render(float param_1,Background_Volcano *this,undefined4 *param_3)

{
  long lVar1;
  bool bVar2;
  long lVar3;
  ulong uVar4;
  ulong uVar5;
  undefined4 local_68;
  undefined4 local_64;
  undefined4 local_60;
  undefined4 local_5c;
  long local_58;

  lVar1 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  local_60 = *param_3;
  local_5c = param_3[1];
  Background_Customizable::Render((Background_Customizable *)this,&local_60);
  if ((0.1 < param_1) && (lVar3 = *(long *)(this + 0x278), *(long *)(this + 0x280) != lVar3)) {
    uVar4 = 0;
    uVar5 = 1;
    do {
      local_68 = *param_3;
      local_64 = param_3[1];
      Background_Customizable::RenderObject::Render
                ((RenderObject *)(lVar3 + uVar4 * 0x428),&local_68);
      lVar3 = *(long *)(this + 0x278);
      bVar2 = uVar5 < (ulong)((*(long *)(this + 0x280) - lVar3 >> 3) * 0x133f84cfe133f84d);
      uVar4 = uVar5;
      uVar5 = (ulong)((int)uVar5 + 1);
    } while (bVar2);
  }
  if (lVar1 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}
