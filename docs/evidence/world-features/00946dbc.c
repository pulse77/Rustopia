/* WARNING: Removing unreachable block (ram,0x00946e20) */
/* TileExtra::GetCurrentWeather(unsigned int) */

undefined4 __thiscall TileExtra::GetCurrentWeather(TileExtra *this,uint param_1)

{
  ulong uVar1;
  TileExtra TVar2;
  undefined4 *puVar3;
  undefined4 *__dest;
  ulong uVar4;
  undefined4 *puVar5;
  undefined4 *__src;
  undefined4 uVar6;
  ulong uVar7;
  undefined4 *puVar8;

  TVar2 = this[9];
  if (((byte)TVar2 >> 2 & 1) == 0) {
    __src = (undefined4 *)0x0;
    puVar5 = (undefined4 *)0x0;
  }
  else {
    __src = operator_new(4);
    puVar5 = __src + 1;
    *__src = 0x26;
    TVar2 = this[9];
  }
  puVar3 = puVar5;
  if (((byte)TVar2 >> 3 & 1) != 0) {
    uVar7 = (long)puVar5 - (long)__src >> 2;
    uVar4 = 1;
    if (uVar7 != 0) {
      uVar4 = uVar7;
    }
    uVar1 = 0x3fffffffffffffff;
    if (!CARRY8(uVar4,uVar7) && uVar4 + uVar7 >> 0x3e == 0) {
      uVar1 = uVar4 + uVar7;
    }
    if (uVar1 == 0) {
      puVar3 = (undefined4 *)0x0;
    }
    else {
      if (uVar1 >> 0x3e != 0) {
                    /* WARNING: Subroutine does not return */
        FUN_010ec2d4();
      }
      puVar3 = operator_new(uVar1 << 2);
    }
    puVar3[uVar7] = 0x27;
    if (uVar7 != 0) {
      memmove(puVar3,__src,(long)puVar5 - (long)__src);
    }
    if (__src != (undefined4 *)0x0) {
      operator_delete(__src);
    }
    TVar2 = this[9];
    puVar5 = puVar3 + uVar1;
    __src = puVar3;
    puVar3 = puVar3 + uVar7 + 1;
  }
  __dest = __src;
  puVar8 = puVar3;
  if (((byte)TVar2 >> 4 & 1) != 0) {
    if (puVar3 == puVar5) {
      uVar7 = (long)puVar3 - (long)__src >> 2;
      uVar4 = 1;
      if (uVar7 != 0) {
        uVar4 = uVar7;
      }
      uVar1 = 0x3fffffffffffffff;
      if (!CARRY8(uVar4,uVar7) && uVar4 + uVar7 >> 0x3e == 0) {
        uVar1 = uVar4 + uVar7;
      }
      if (uVar1 == 0) {
        __dest = (undefined4 *)0x0;
      }
      else {
        if (uVar1 >> 0x3e != 0) {
                    /* WARNING: Subroutine does not return */
          FUN_010ec2d4();
        }
        __dest = operator_new(uVar1 << 2);
      }
      __dest[uVar7] = 0x28;
      if (uVar7 != 0) {
        memmove(__dest,__src,(long)puVar3 - (long)__src);
      }
      puVar8 = __dest + uVar7 + 1;
      if (__src != (undefined4 *)0x0) {
        operator_delete(__src);
      }
    }
    else {
      puVar8 = puVar3 + 1;
      *puVar3 = 0x28;
    }
  }
  uVar4 = (long)puVar8 - (long)__dest >> 2;
  if (uVar4 == 0) {
    uVar6 = 0;
  }
  else if (param_1 < uVar4) {
    uVar6 = __dest[param_1];
  }
  else {
    uVar6 = 0;
  }
  if (__dest != (undefined4 *)0x0) {
    operator_delete(__dest);
  }
  return uVar6;
}
