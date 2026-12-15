
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Customizable::RenderForeground(CL_Vec2<float>, float) */

void __thiscall
Background_Customizable::RenderForeground
          (float param_1,Background_Customizable *this,undefined4 *param_3)

{
  undefined4 uVar1;
  undefined4 uVar2;
  long lVar3;
  long lVar4;
  long lVar5;
  long lVar6;
  undefined4 local_60;
  undefined4 uStack_5c;
  long local_58;
  
  lVar3 = ___stack_chk_guard;
  local_58 = ___stack_chk_guard;
  if ((0.1 < param_1) &&
     (lVar4 = *(long *)(this + 0x250),
     0 < (int)((ulong)(*(long *)(this + 600) - lVar4) >> 3) * -0x1ecc07b3)) {
    uVar1 = *param_3;
    uVar2 = param_3[1];
    lVar5 = 0;
    lVar6 = 0;
    do {
      local_60 = uVar1;
      uStack_5c = uVar2;
      RenderObject::Render((RenderObject *)(lVar4 + lVar5),&local_60);
      lVar4 = *(long *)(this + 0x250);
      lVar6 = lVar6 + 1;
      lVar5 = lVar5 + 0x428;
    } while (lVar6 < (int)((ulong)(*(long *)(this + 600) - lVar4) >> 3) * -0x1ecc07b3);
  }
  if (lVar3 == local_58) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

