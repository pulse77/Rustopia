void FUN_140251c90(undefined8 param_1,longlong param_2)

{
  uint uVar1;
  char cVar2;
  ushort uVar3;
  ushort uVar4;
  undefined2 uVar5;
  int iVar6;
  undefined4 uVar7;
  undefined8 uVar8;
  undefined8 uVar9;
  longlong lVar10;
  undefined1 local_res10 [8];
  float local_28;
  float local_24;
  
  if (param_2 != 0) {
    cVar2 = FUN_140292e1c(param_2);
    if ((cVar2 != '\0') && (cVar2 = FUN_1402470e0(param_1), cVar2 != '\0')) {
      uVar3 = FUN_140292e3c(param_2);
      uVar4 = FUN_140292ca0(param_2);
      uVar5 = *(undefined2 *)(param_2 + 0xc);
      local_28 = (float)uVar4;
      local_24 = (float)uVar3;
      uVar8 = FUN_14028f8e4(param_2,local_res10);
      uVar9 = FUN_1400a6e70();
      FUN_1401aa9f8(uVar9,uVar8,&local_28,6,uVar5);
      DAT_14040b7ac = DAT_14040b7ac + 1;
    }
    uVar5 = FUN_140292ca0(param_2);
    uVar8 = FUN_1400a20d8();
    lVar10 = FUN_140278860(uVar8,uVar5);
    iVar6 = FUN_1402761f4(lVar10);
    if ((*(int *)(lVar10 + 0x1d8) != iVar6) && (cVar2 = FUN_1402470e0(param_1), cVar2 != '\0')) {
      uVar1 = *(uint *)(lVar10 + 0x1d8);
      uVar3 = FUN_140292ca0(param_2);
      local_28 = (float)uVar3;
      local_24 = (float)uVar1;
      uVar7 = FUN_1402761f4(lVar10);
      uVar8 = FUN_14028f8e4(param_2,local_res10);
      uVar9 = FUN_1400a6e70();
      FUN_1401aa9f8(uVar9,uVar8,&local_28,9,uVar7);
    }
  }
  return;
}
