/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140b02940(longlong param_1,longlong param_2)

{
  undefined2 uVar1;
  short sVar2;
  undefined8 *puVar3;
  longlong lVar4;
  undefined8 uVar5;
  undefined8 uVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  longlong *plVar9;
  undefined8 uVar10;
  uint uVar11;
  undefined1 auStack_1a8 [32];
  undefined8 uStack_188;
  undefined1 uStack_178;
  uint auStack_170 [2];
  undefined8 *puStack_168;
  undefined8 uStack_160;
  undefined8 uStack_158;
  ulonglong uStack_150;
  longlong lStack_148;
  longlong lStack_140;
  longlong lStack_138;
  ulonglong uStack_130;
  ulonglong auStack_128 [4];
  undefined1 uStack_108;
  undefined7 uStack_107;
  undefined8 uStack_f8;
  ulonglong uStack_f0;
  undefined1 uStack_e8;
  undefined7 uStack_e7;
  undefined8 uStack_d8;
  ulonglong uStack_d0;
  longlong alStack_c8 [3];
  ulonglong uStack_b0;
  undefined1 uStack_a8;
  undefined7 uStack_a7;
  undefined8 uStack_98;
  ulonglong uStack_90;
  undefined1 uStack_88;
  undefined7 uStack_87;
  undefined8 uStack_78;
  ulonglong uStack_70;
  longlong alStack_68 [3];
  ulonglong uStack_50;
  ulonglong uStack_48;
  
  uStack_48 = DAT_14229bcc0 ^ (ulonglong)auStack_1a8;
  auStack_170[0] = 0;
  if (param_2 == 0) {
    uStack_160 = 0;
    uStack_158 = 3;
    uStack_150 = 0xf;
    puStack_168 = (undefined8 *)0x412f4e;
    lStack_140 = 0;
    lStack_138 = 3;
    uStack_130 = 0xf;
    lStack_148 = 0x412f4e;
    auStack_128[1] = 0;
    auStack_128[2] = 4;
    auStack_128[3] = 0xf;
    auStack_128[0] = 0x6c6c756e;
    uVar11 = 0x2a;
  }
  else {
    FUN_14084c160(&uStack_108,*(undefined1 *)(param_2 + 0x55));
    auStack_170[0] = 0x41;
    FUN_14084c160(&uStack_e8,*(undefined1 *)(param_2 + 0x54));
    auStack_170[0] = 0xc5;
    uVar1 = FUN_140c6d720(param_2);
    FUN_14084c160(alStack_c8,uVar1);
    uVar11 = 0x1d5;
  }
  auStack_170[0] = uVar11;
  puVar3 = (undefined8 *)FUN_14061f3e0(0x40);
  *puVar3 = 0x656863756f546e4f;
  puVar3[1] = 0x20796c6461654464;
  puVar3[2] = 0x662064656c6c6163;
  puVar3[3] = 0x20656c697420726f;
  puVar3[4] = 0x6f70207461207d7b;
  puVar3[5] = 0x28206e6f69746973;
  *(undefined4 *)(puVar3 + 6) = 0x202c7d7b;
  *(undefined2 *)((longlong)puVar3 + 0x34) = 0x7d7b;
  *(undefined1 *)((longlong)puVar3 + 0x36) = 0x29;
  *(undefined1 *)((longlong)puVar3 + 0x37) = 0;
  thunk_FUN_141833360(puVar3,0x40);
  if (((uVar11 & 0x20) != 0) && (uVar11 = uVar11 & 0xffffffdf, 0xf < auStack_128[3])) {
    if ((0xfff < auStack_128[3] + 1) &&
       (0x1f < (auStack_128[0] - *(longlong *)(auStack_128[0] - 8)) - 8)) {
      uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_1417c8738(0,0,0,0);
    }
    thunk_FUN_141833360();
  }
  if (((uVar11 & 0x10) != 0) && (uVar11 = uVar11 & 0xffffffef, 0xf < uStack_b0)) {
    if ((0xfff < uStack_b0 + 1) && (0x1f < (alStack_c8[0] - *(longlong *)(alStack_c8[0] + -8)) - 8U)
       ) {
      uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_1417c8738(0,0,0,0);
    }
    thunk_FUN_141833360();
  }
  if (((uVar11 & 8) != 0) && (uVar11 = uVar11 & 0xfffffff7, 0xf < uStack_130)) {
    if ((0xfff < uStack_130 + 1) && (0x1f < (lStack_148 - *(longlong *)(lStack_148 + -8)) - 8U)) {
      uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_1417c8738(0,0,0,0);
    }
    thunk_FUN_141833360();
  }
  if (((uVar11 & 4) != 0) && (uVar11 = uVar11 & 0xfffffffb, 0xf < uStack_d0)) {
    if ((0xfff < uStack_d0 + 1) &&
       (0x1f < (CONCAT71(uStack_e7,uStack_e8) - *(longlong *)(CONCAT71(uStack_e7,uStack_e8) + -8)) -
               8U)) {
      uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_1417c8738(0,0,0,0);
    }
    thunk_FUN_141833360();
  }
  if (((uVar11 & 2) != 0) && (uVar11 = uVar11 & 0xfffffffd, 0xf < uStack_150)) {
    if ((0xfff < uStack_150 + 1) &&
       (0x1f < (ulonglong)((longlong)puStack_168 + (-8 - puStack_168[-1])))) {
      uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_1417c8738(0,0,0,0);
    }
    thunk_FUN_141833360();
  }
  if (((uVar11 & 1) != 0) && (0xf < uStack_f0)) {
    if ((0xfff < uStack_f0 + 1) &&
       (0x1f < (CONCAT71(uStack_107,uStack_108) -
               *(longlong *)(CONCAT71(uStack_107,uStack_108) + -8)) - 8U)) {
      uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_1417c8738(0,0,0,0);
    }
    thunk_FUN_141833360();
  }
  if (*(int *)(param_1 + 0x140) != 0) {
    return;
  }
  if ((param_2 != 0) && (sVar2 = FUN_140c6d720(param_2), sVar2 == 0x18fe)) {
    FUN_140c6e4f0(param_2,auStack_170);
    FUN_1409daed0(param_1 + 0x368,1,auStack_170);
  }
  *(undefined4 *)(param_1 + 0x140) = 2;
  FUN_140afe2b0(param_1,0);
  if (param_2 == 0) {
    lVar4 = FUN_1409911f0();
    uVar10 = *(undefined8 *)(*(longlong *)(lVar4 + 0xad0) + 0x90);
    puStack_168 = (undefined8 *)0x0;
    uStack_160 = 0;
    uStack_158 = 0;
    uStack_150 = 0;
    puStack_168 = (undefined8 *)FUN_14061f3e0(0x20);
    uStack_158 = 0x15;
    uStack_150 = 0x1f;
    *puStack_168 = 0x727c6e6f69746361;
    puStack_168[1] = 0x735f6e7761707365;
    *(undefined4 *)(puStack_168 + 2) = 0x656b6970;
    *(undefined1 *)((longlong)puStack_168 + 0x14) = 10;
    *(undefined1 *)((longlong)puStack_168 + 0x15) = 0;
    FUN_140c57a90(2,&puStack_168,uVar10);
    if (uStack_150 < 0x10) goto LAB_140b030a7;
    if ((0xfff < uStack_150 + 1) &&
       (0x1f < (ulonglong)((longlong)puStack_168 + (-8 - puStack_168[-1])))) {
      uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_1417c8738(0,0,0,0);
    }
  }
  else {
    FUN_140c6bf70(param_2);
    lVar4 = FUN_1409911f0();
    uVar10 = *(undefined8 *)(*(longlong *)(lVar4 + 0xad0) + 0x90);
    uVar5 = FUN_140aec5d0(alStack_68,&DAT_141d63144);
    uVar6 = FUN_14073fe70(&uStack_e8,*(undefined1 *)(param_2 + 0x55));
    uVar7 = FUN_140aec5d0(&uStack_108,&DAT_141d63144);
    uVar8 = FUN_14073fe70(&uStack_88,*(undefined1 *)(param_2 + 0x54));
    uVar8 = FUN_140a25460(&uStack_a8,&UNK_141d69630,uVar8);
    FUN_14098afe0(&puStack_168,uStack_178,uVar8,uVar7);
    plVar9 = (longlong *)FUN_1407a4650(&puStack_168,&UNK_141d69628,6);
    lStack_148 = *plVar9;
    lStack_140 = plVar9[1];
    lStack_138 = plVar9[2];
    uStack_130 = plVar9[3];
    plVar9[2] = 0;
    plVar9[3] = 0xf;
    *(undefined1 *)plVar9 = 0;
    FUN_14098afe0(alStack_c8,uStack_178,&lStack_148,uVar6);
    FUN_14098afe0(auStack_128,uStack_178,alStack_c8,uVar5);
    FUN_140c57a90(2,auStack_128,uVar10);
    if (0xf < auStack_128[3]) {
      if ((0xfff < auStack_128[3] + 1) &&
         (0x1f < (auStack_128[0] - *(longlong *)(auStack_128[0] - 8)) - 8)) {
        uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_1417c8738(0,0,0,0);
      }
      thunk_FUN_141833360();
    }
    auStack_128[2] = 0;
    auStack_128[3] = 0xf;
    auStack_128[0] = auStack_128[0] & 0xffffffffffffff00;
    if (0xf < uStack_b0) {
      if ((0xfff < uStack_b0 + 1) &&
         (0x1f < (alStack_c8[0] - *(longlong *)(alStack_c8[0] + -8)) - 8U)) {
        uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_1417c8738(0,0,0,0);
      }
      thunk_FUN_141833360();
    }
    if (0xf < uStack_130) {
      if ((0xfff < uStack_130 + 1) && (0x1f < (lStack_148 - *(longlong *)(lStack_148 + -8)) - 8U)) {
        uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_1417c8738(0,0,0,0);
      }
      thunk_FUN_141833360();
    }
    if (0xf < uStack_150) {
      if ((0xfff < uStack_150 + 1) &&
         (0x1f < (ulonglong)((longlong)puStack_168 + (-8 - puStack_168[-1])))) {
        uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_1417c8738(0,0,0,0);
      }
      thunk_FUN_141833360();
    }
    uStack_158 = 0;
    uStack_150 = 0xf;
    puStack_168 = (undefined8 *)((ulonglong)puStack_168 & 0xffffffffffffff00);
    if (0xf < uStack_90) {
      if ((0xfff < uStack_90 + 1) &&
         (0x1f < (CONCAT71(uStack_a7,uStack_a8) - *(longlong *)(CONCAT71(uStack_a7,uStack_a8) + -8))
                 - 8U)) {
        uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_1417c8738(0,0,0,0);
      }
      thunk_FUN_141833360();
    }
    uStack_98 = 0;
    uStack_90 = 0xf;
    uStack_a8 = 0;
    if (0xf < uStack_70) {
      if ((0xfff < uStack_70 + 1) &&
         (0x1f < (CONCAT71(uStack_87,uStack_88) - *(longlong *)(CONCAT71(uStack_87,uStack_88) + -8))
                 - 8U)) {
        uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_1417c8738(0,0,0,0);
      }
      thunk_FUN_141833360();
    }
    uStack_78 = 0;
    uStack_70 = 0xf;
    uStack_88 = 0;
    if (0xf < uStack_f0) {
      if ((0xfff < uStack_f0 + 1) &&
         (0x1f < (CONCAT71(uStack_107,uStack_108) -
                 *(longlong *)(CONCAT71(uStack_107,uStack_108) + -8)) - 8U)) {
        uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_1417c8738(0,0,0,0);
      }
      thunk_FUN_141833360();
    }
    uStack_f8 = 0;
    uStack_f0 = 0xf;
    uStack_108 = 0;
    if (0xf < uStack_d0) {
      if ((0xfff < uStack_d0 + 1) &&
         (0x1f < (CONCAT71(uStack_e7,uStack_e8) - *(longlong *)(CONCAT71(uStack_e7,uStack_e8) + -8))
                 - 8U)) {
        uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
        FUN_1417c8738(0,0,0,0);
      }
      thunk_FUN_141833360();
    }
    uStack_d8 = 0;
    uStack_d0 = 0xf;
    uStack_e8 = 0;
    if (uStack_50 < 0x10) goto LAB_140b030a7;
    if ((0xfff < uStack_50 + 1) && (0x1f < (alStack_68[0] - *(longlong *)(alStack_68[0] + -8)) - 8U)
       ) {
      uStack_188 = 0;
                    /* WARNING: Subroutine does not return */
      FUN_1417c8738(0,0,0,0);
    }
  }
  thunk_FUN_141833360();
LAB_140b030a7:
  uVar10 = FUN_140b3c030();
  FUN_140b49510(uVar10);
  return;
}
