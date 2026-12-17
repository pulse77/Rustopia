/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140b11f10(longlong param_1,longlong param_2)

{
  longlong lVar1;
  undefined1 uVar2;
  undefined1 uVar3;
  byte bVar4;
  bool bVar5;
  undefined2 uVar6;
  longlong lVar7;
  longlong lVar8;
  longlong lVar9;
  float fVar10;
  undefined8 *puStack_68;
  undefined8 uStack_60;
  undefined8 uStack_58;
  undefined8 uStack_50;
  
  lVar1 = param_1 + 0x368;
  *(byte *)(param_1 + 0x61) = (byte)(*(uint *)(param_2 + 8) >> 4) & 1;
  *(byte *)(param_1 + 0xe0) = (byte)(*(uint *)(param_2 + 8) >> 5) & 1;
  *(byte *)(param_1 + 0xe1) = (byte)(*(uint *)(param_2 + 8) >> 0x11) & 1;
  *(byte *)(param_1 + 0x1a9) = (byte)(*(uint *)(param_2 + 8) >> 0x14) & 1;
  *(byte *)(param_1 + 0xe8) = (byte)(*(uint *)(param_2 + 8) >> 0x12) & 1;
  *(byte *)(param_1 + 0xe9) = (byte)(*(uint *)(param_2 + 8) >> 0x13) & 1;
  *(byte *)(param_1 + 0xea) = (byte)((uint)*(undefined4 *)(param_2 + 8) >> 0x1a) & 1;
  if ((*(uint *)(param_2 + 8) & 0x200000) == 0) {
    if (*(char *)(param_1 + 0x2988) == '\x19') {
      *(undefined1 *)(param_1 + 0x2988) = 3;
    }
  }
  else {
    FUN_1409da7f0(lVar1);
  }
  if ((*(char *)(param_1 + 0x1a9) == '\0') || ((*(byte *)(param_1 + 400) & 1) != 0)) {
    fVar10 = *(float *)(param_1 + 500) - *(float *)(param_1 + 0x200) * 0.5;
  }
  else {
    fVar10 = *(float *)(param_1 + 0x204);
  }
  *(float *)(param_1 + 0x2fd8) = fVar10;
  lVar7 = FUN_140b3c030();
  lVar9 = 0;
  lVar8 = *(longlong *)(lVar7 + 0x110) + 0x88;
  if (*(longlong *)(lVar7 + 0x110) == 0) {
    lVar8 = lVar9;
  }
  lVar7 = lVar9;
  if (lVar8 != 0) {
    lVar7 = FUN_140c9a640(lVar8,*(undefined2 *)(param_2 + 0xc));
  }
  if (((*(uint *)(param_2 + 8) & 0x8000) != 0) && (lVar7 != 0)) {
    uVar2 = *(undefined1 *)(lVar7 + 0x55);
    uVar3 = *(undefined1 *)(lVar7 + 0x54);
    uVar6 = FUN_140c6d720(lVar7);
    FUN_140b03240(param_1,uVar6,uVar3,uVar2);
  }
  if ((*(byte *)(param_2 + 8) & 0x40) != 0) {
    FUN_140afd0c0(param_1);
  }
  bVar5 = true;
  if ((*(uint *)(param_2 + 8) & 0x10000) != 0) {
    uStack_60 = 0x7661772e6863;
    uStack_58 = 0xe;
    uStack_50 = 0xf;
    puStack_68 = (undefined8 *)0x756f2f6f69647561;
    FUN_140b05ec0(param_1,&puStack_68);
    if (*(longlong *)(param_1 + 0x128) == 0) {
      *(uint *)(param_1 + 0x13c) = *(uint *)(param_1 + 0x13c) | 0x10000;
    }
    FUN_1409b8f00(lVar1,1);
  }
  if ((*(uint *)(param_2 + 8) & 0x10000000) != 0) {
    FUN_140afafe0(param_1);
  }
  if ((char)*(uint *)(param_2 + 8) < '\0') {
    if ((*(short *)(param_2 + 0xc) == 0) || ((*(uint *)(param_2 + 8) >> 0xf & 1) != 0)) {
      bVar5 = false;
    }
    if (bVar5) {
      lVar9 = lVar7;
    }
    FUN_140afd690(param_1,lVar9);
  }
  if ((*(uint *)(param_2 + 8) & 0x1000) != 0) {
    FUN_1409bea50(lVar1);
  }
  if ((*(uint *)(param_2 + 8) & 0x100) != 0) {
    FUN_140afe2b0(param_1,0);
  }
  if ((*(uint *)(param_2 + 8) & 0x2000) != 0) {
    FUN_140b00390(param_1);
  }
  if ((*(uint *)(param_2 + 8) & 0x4000) != 0) {
    uStack_58 = 0;
    uStack_50 = 0;
    puStack_68 = (undefined8 *)0x0;
    uStack_60 = 0;
    puStack_68 = (undefined8 *)FUN_14061f3e0(0x20);
    uStack_58 = 0x18;
    uStack_50 = 0x1f;
    *puStack_68 = 0x626f2f6f69647561;
    puStack_68[1] = 0x6c6f635f7463656a;
    puStack_68[2] = 0x7661772e7463656c;
    *(undefined1 *)(puStack_68 + 3) = 0;
    FUN_140b05ec0(param_1,&puStack_68);
  }
  if (((*(uint *)(param_2 + 8) >> 8 & 1) == 0) && ((*(uint *)(param_2 + 8) & 0x280) != 0)) {
    FUN_1409bea40(lVar1);
  }
  if ((*(uint *)(param_2 + 8) & 0x40000000) != 0) {
    bVar4 = *(byte *)(param_1 + 0x61);
    *(undefined1 *)(param_1 + 0x2a14) = 4;
    fVar10 = (float)FUN_1417f1270(*(undefined4 *)(param_1 + 0x1d0),*(undefined4 *)(param_1 + 0x1cc))
    ;
    fVar10 = (float)FUN_1412ba390((fVar10 * 180.0) / 3.1415927 - 90.0);
    *(float *)(param_1 + 0x2a08) = fVar10 * (1.0 - ((float)bVar4 + (float)bVar4));
  }
  _DAT_14235ba48 = _DAT_14235ba4c + 1.0;
  _DAT_14235ba40 = _DAT_14235ba4c * 0.5 + 1.0;
  return;
}
