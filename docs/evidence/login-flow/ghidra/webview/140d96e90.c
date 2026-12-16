
/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140d96e90(longlong param_1,undefined8 param_2)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  longlong *plVar5;
  undefined1 auStack_108 [32];
  ulonglong uStack_e8;
  undefined4 uStack_e0;
  undefined4 uStack_d8;
  undefined **ppuStack_c8;
  undefined8 *puStack_c0;
  undefined8 uStack_b8;
  undefined8 uStack_b0;
  ulonglong uStack_a8;
  undefined *puStack_98;
  longlong lStack_90;
  undefined1 auStack_80 [32];
  undefined **ppuStack_60;
  undefined8 uStack_58;
  undefined8 uStack_50;
  undefined8 uStack_48;
  undefined8 uStack_40;
  undefined8 uStack_38;
  undefined8 uStack_30;
  ulonglong uStack_28;
  
  uStack_28 = DAT_142221bc0 ^ (ulonglong)auStack_108;
  plVar5 = (longlong *)0x0;
  *(undefined8 *)(param_1 + 0x10) = param_2;
  ppuStack_c8 = (undefined **)FUN_14175de24(0xa8);
  if (ppuStack_c8 != (undefined **)0x0) {
    plVar5 = (longlong *)FUN_140d94ca0(ppuStack_c8,0,_DAT_1424017c0);
  }
  puVar2 = DAT_1423ff9f0;
  if (DAT_1423ff9f0 != (undefined8 *)0x0) {
    puVar1 = (undefined8 *)*DAT_1423ff9f0;
    DAT_1423ff9f0 = plVar5;
    (*(code *)*puVar1)(puVar2,1);
    plVar5 = DAT_1423ff9f0;
  }
  DAT_1423ff9f0 = plVar5;
  plVar5 = DAT_1423ff9f0;
  puStack_c0 = (undefined8 *)0x0;
  uStack_b8 = 0;
  uStack_b0 = 0;
  uStack_a8 = 0;
  puStack_c0 = (undefined8 *)FUN_140607280(0x80);
  uStack_b0 = 0x7f;
  uStack_a8 = 0x7f;
  *puStack_c0 = 0x202020202020200a;
  puStack_c0[1] = 0x2020202020202020;
  puStack_c0[2] = 0x2e776f646e697720;
  puStack_c0[3] = 0x3d2064616f6c6e6f;
  puStack_c0[4] = 0x200a7b3e3d292820;
  puStack_c0[5] = 0x2020202020202020;
  puStack_c0[6] = 0x2020202020202020;
  puStack_c0[7] = 0x2e776f646e697720;
  puStack_c0[8] = 0x7728646564616f6c;
  puStack_c0[9] = 0x6f6c2e776f646e69;
  puStack_c0[10] = 0x682e6e6f69746163;
  puStack_c0[0xb] = 0x20200a3b29666572;
  puStack_c0[0xc] = 0x2020202020202020;
  puStack_c0[0xd] = 0x3b7d202020202020;
  puStack_c0[0xe] = 0x202020202020200a;
  *(undefined4 *)(puStack_c0 + 0xf) = 0x20202020;
  *(undefined2 *)((longlong)puStack_c0 + 0x7c) = 0x2020;
  *(undefined1 *)((longlong)puStack_c0 + 0x7e) = 0x20;
  *(undefined1 *)((longlong)puStack_c0 + 0x7f) = 0;
  (**(code **)(*plVar5 + 0x70))(plVar5,&puStack_c0);
  uStack_58 = 0;
  uStack_50 = 0;
  uStack_48 = 0;
  uStack_40 = 0;
  uStack_38 = 0;
  uStack_30 = 0;
  if (0xf < uStack_a8) {
    if ((0xfff < uStack_a8 + 1) &&
       (0x1f < (ulonglong)((longlong)puStack_c0 + (-8 - puStack_c0[-1])))) {
      uStack_e8 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  ppuStack_c8 = &puStack_98;
  puStack_98 = &UNK_141d57f48;
  ppuStack_60 = &puStack_98;
  uStack_b8 = 0;
  uStack_b0 = 6;
  uStack_a8 = 0xf;
  puStack_c0 = (undefined8 *)0x646564616f6c;
  uStack_e8 = 0;
  lStack_90 = param_1;
  FUN_140d9a2d0(DAT_1423ff9f0,&uStack_58,&puStack_c0,&puStack_98);
  if ((char)uStack_30 != '\0') {
    FUN_14063c130(&uStack_50);
  }
  if (0xf < uStack_a8) {
    if ((0xfff < uStack_a8 + 1) &&
       (0x1f < (ulonglong)((longlong)puStack_c0 + (-8 - puStack_c0[-1])))) {
      uStack_e8 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  ppuStack_c8 = &puStack_98;
  puStack_98 = &UNK_141d57fb8;
  ppuStack_60 = &puStack_98;
  uStack_b0 = 0xb;
  uStack_a8 = 0xf;
  puStack_c0 = (undefined8 *)0x746e6f6365676170;
  uStack_b8 = 0x746e65;
  uStack_e8 = 0;
  lStack_90 = param_1;
  FUN_140d9a2d0(DAT_1423ff9f0,&uStack_58,&puStack_c0,&puStack_98);
  if ((char)uStack_30 != '\0') {
    FUN_14063c130(&uStack_50);
  }
  if (0xf < uStack_a8) {
    if ((0xfff < uStack_a8 + 1) &&
       (0x1f < (ulonglong)((longlong)puStack_c0 + (-8 - puStack_c0[-1])))) {
      uStack_e8 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  plVar5 = DAT_1423ff9f0;
  ppuStack_c8 = &puStack_98;
  puStack_98 = &UNK_141d57ff0;
  ppuStack_60 = &puStack_98;
  puStack_c0 = (undefined8 *)0x0;
  uStack_b8 = 0;
  lStack_90 = param_1;
  puStack_c0 = (undefined8 *)FUN_140607280(0x20);
  uStack_b0 = 0x10;
  uStack_a8 = 0x1f;
  *puStack_c0 = 0x736e69676f6c6e6f;
  puStack_c0[1] = 0x6e6f697463656c65;
  *(undefined1 *)(puStack_c0 + 2) = 0;
  uStack_e8 = 0;
  FUN_140d9a2d0(plVar5,&uStack_58,&puStack_c0,&puStack_98);
  if ((char)uStack_30 != '\0') {
    FUN_14063c130(&uStack_50);
  }
  if (0xf < uStack_a8) {
    if ((0xfff < uStack_a8 + 1) &&
       (0x1f < (ulonglong)((longlong)puStack_c0 + (-8 - puStack_c0[-1])))) {
      uStack_e8 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  ppuStack_c8 = &puStack_98;
  puStack_98 = &UNK_141d57ff0;
  ppuStack_60 = &puStack_98;
  uStack_b0 = 0xf;
  uStack_a8 = 0xf;
  puStack_c0 = (undefined8 *)0x6573656d616e6e6f;
  uStack_b8 = 0x6e6f697463656c;
  uStack_e8 = 0;
  lStack_90 = param_1;
  FUN_140d9a2d0(DAT_1423ff9f0,&uStack_58,&puStack_c0,&puStack_98);
  if ((char)uStack_30 != '\0') {
    FUN_14063c130(&uStack_50);
  }
  if (0xf < uStack_a8) {
    if ((0xfff < uStack_a8 + 1) &&
       (0x1f < (ulonglong)((longlong)puStack_c0 + (-8 - puStack_c0[-1])))) {
      uStack_e8 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_141770bb8(0,0,0,0);
    }
    thunk_FUN_1417db760();
  }
  uStack_e8 = uStack_e8 & 0xffffffff00000000;
  (**(code **)(*DAT_1423ff9f0 + 0x68))(DAT_1423ff9f0,0xff,0xff,0xff);
  uVar3 = FUN_14126ca20();
  uVar4 = FUN_14126ca00();
  (**(code **)(*DAT_1423ff9f0 + 0x20))(DAT_1423ff9f0,&puStack_98);
  if ((char)lStack_90 == '\0') {
    puStack_c0 = (undefined8 *)0x0;
    uStack_b8 = 0;
    uStack_b0 = 0;
    FUN_140d949b0(&puStack_c0);
                    /* WARNING: Subroutine does not return */
    FUN_14175fd24(&puStack_c0,&UNK_14220d720);
  }
  uStack_d8 = 0x30;
  uStack_e8 = CONCAT44(uStack_e8._4_4_,uVar4);
  uStack_e0 = uVar3;
  FUN_142c88265(puStack_98,0,0,0);
  if ((char)ppuStack_60 != '\0') {
    FUN_14063c130(auStack_80);
  }
  return;
}

