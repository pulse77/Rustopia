
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* Background_Customizable::RenderBackgroundObjects(CL_Vec2<float>, float) */

void Background_Customizable::RenderBackgroundObjects(long param_1,undefined4 *param_2)

{
  long lVar1;
  long lVar2;
  long lVar3;
  long lVar4;
  undefined4 local_50;
  undefined4 local_4c;
  long local_48;
  
  lVar1 = ___stack_chk_guard;
  local_48 = ___stack_chk_guard;
  lVar2 = *(long *)(param_1 + 0x220);
  if (0 < (int)((ulong)(*(long *)(param_1 + 0x228) - lVar2) >> 3) * -0x1ecc07b3) {
    lVar3 = 0;
    lVar4 = 0;
    do {
      local_50 = *param_2;
      local_4c = param_2[1];
      RenderObject::Render((RenderObject *)(lVar2 + lVar3),&local_50);
      lVar2 = *(long *)(param_1 + 0x220);
      lVar4 = lVar4 + 1;
      lVar3 = lVar3 + 0x428;
    } while (lVar4 < (int)((ulong)(*(long *)(param_1 + 0x228) - lVar2) >> 3) * -0x1ecc07b3);
  }
  if (lVar1 == local_48) {
    return;
  }
                    /* WARNING: Subroutine does not return */
  __stack_chk_fail();
}

