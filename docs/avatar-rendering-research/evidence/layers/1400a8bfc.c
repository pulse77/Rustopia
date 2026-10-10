
void FUN_1400a8bfc(longlong param_1,longlong param_2)

{
  ulonglong *puVar1;
  undefined2 uVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 *puVar5;
  ulonglong uVar6;
  undefined8 *puVar7;
  ulonglong uVar8;
  longlong lVar9;
  ulonglong uVar10;
  longlong local_res8;
  
  uVar8 = 0;
  if (*(char *)(param_1 + 0x125d) == '\0') {
    uVar4 = FUN_140246ce0(param_2);
    FUN_140257988(param_1 + 0x1360,uVar4,param_1);
  }
  puVar5 = (undefined8 *)FUN_140246ce0(param_2);
  puVar7 = (undefined8 *)(param_1 + 0x10);
  uVar4 = puVar5[1];
  *puVar7 = *puVar5;
  *(undefined8 *)(param_1 + 0x18) = uVar4;
  *(undefined2 *)(param_1 + 0x20) = *(undefined2 *)(puVar5 + 2);
  if ((*(short *)(param_1 + 0x12) == 0x6f4) && ((*(byte *)(param_1 + 0x1226) & 1) == 0)) {
    *(undefined4 *)(param_1 + 0x133c) = 0x41300000;
    *(undefined4 *)(param_1 + 0x1340) = 0xc1d00000;
  }
  else if ((*(short *)(param_1 + 0x16) == 0x1cd8) &&
          (((*(uint *)(param_1 + 0x1228) >> 0x13 & 1) != 0 &&
           ((*(byte *)(param_1 + 0x1226) & 1) == 0)))) {
    *(undefined4 *)(param_1 + 0x133c) = 0;
    *(undefined4 *)(param_1 + 0x1340) = 0xc1700000;
  }
  else {
    *(undefined8 *)(param_1 + 0x133c) = 0;
  }
  *(undefined4 *)(param_1 + 0x1030) = *(undefined4 *)(param_2 + 0x350);
  if (DAT_14040a878 < 127.498) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  puVar1 = (ulonglong *)(param_1 + 0x1600);
  puVar5 = (undefined8 *)*puVar1;
  uVar6 = (*(longlong *)(param_1 + 0x1608) - (longlong)puVar5) + 7U >> 3;
  if (*(undefined8 **)(param_1 + 0x1608) < puVar5) {
    uVar6 = uVar8;
  }
  uVar10 = uVar8;
  if (uVar6 != 0) {
    do {
      (**(code **)(*(longlong *)*puVar5 + 0x110))((longlong *)*puVar5,param_1);
      uVar10 = uVar10 + 1;
      puVar5 = puVar5 + 1;
    } while (uVar10 != uVar6);
  }
  *(undefined4 *)(param_1 + 0x1618) = 0;
  if ((((*(short *)(param_1 + 0x1a) == 0x1568) && (*(short *)(param_1 + 0x1e) == 0x156a)) &&
      (*(short *)(param_1 + 0x12) == 0x156c)) &&
     ((*(short *)(param_1 + 0x18) == 0x1570 && (*(short *)(param_1 + 0x16) == 0x156e)))) {
    puVar7 = (undefined8 *)*puVar1;
    uVar6 = (*(longlong *)(param_1 + 0x1608) - (longlong)puVar7) + 7U >> 3;
    if (*(undefined8 **)(param_1 + 0x1608) < puVar7) {
      uVar6 = uVar8;
    }
    if (uVar6 != 0) {
      do {
        DAT_14040a874 = DAT_14040a874 + 1;
        (**(code **)(*(longlong *)*puVar7 + 0x118))((longlong *)*puVar7,param_1);
        puVar7 = puVar7 + 1;
        DAT_14040a878 = DAT_14040a878 + 0.0;
        uVar8 = uVar8 + 1;
      } while (uVar8 != uVar6);
    }
    *(ulonglong *)(param_1 + 0x1608) = *puVar1;
    uVar4 = FUN_1400f6d20();
    local_res8 = FUN_1400f6e54(uVar4,0x1569);
    if (local_res8 != 0) {
      DAT_14040a874 = DAT_14040a874 - ((int)DAT_14040a870 + (int)DAT_14040a878);
      *(uint *)(param_1 + 0x1618) = *(uint *)(param_1 + 0x1618) | *(uint *)(local_res8 + 0x88);
      FUN_1400d4534(puVar1,&local_res8);
      DAT_14040a874 = DAT_14040a874 + 0x5b;
    }
  }
  else {
    lVar9 = 9;
    DAT_14040a878 = DAT_14040a878 + 282473.0;
    *(ulonglong *)(param_1 + 0x1608) = *puVar1;
    do {
      uVar2 = *(undefined2 *)puVar7;
      uVar4 = FUN_1400f6d20();
      local_res8 = FUN_1400f710c(uVar4,uVar2,*(undefined4 *)(param_1 + 0x1030));
      if (local_res8 == 0) {
        DAT_14040a874 = DAT_14040a874 + 1;
        uVar2 = *(undefined2 *)puVar7;
        uVar4 = FUN_1400f6d20();
        local_res8 = FUN_1400f6e54(uVar4,uVar2);
        if (local_res8 != 0) goto LAB_1400a8eab;
      }
      else {
LAB_1400a8eab:
        *(uint *)(param_1 + 0x1618) = *(uint *)(param_1 + 0x1618) | *(uint *)(local_res8 + 0x88);
        FUN_1400d4534(puVar1,&local_res8);
      }
      puVar7 = (undefined8 *)((longlong)puVar7 + 2);
      lVar9 = lVar9 + -1;
    } while (lVar9 != 0);
    uVar4 = FUN_1400f6d20();
    local_res8 = thunk_FUN_1400f6e54(uVar4,*(undefined4 *)(param_1 + 0x1030));
    if (local_res8 != 0) {
      *(uint *)(param_1 + 0x1618) = *(uint *)(param_1 + 0x1618) | *(uint *)(local_res8 + 0x88);
      FUN_1400d4534(puVar1,&local_res8);
      DAT_14040a874 = DAT_14040a874 + 1;
    }
    *(undefined4 *)(param_1 + 0x126a) = 0;
    iVar3 = FUN_1402d3d58();
    if (iVar3 % 100 == 0x1e) {
      DAT_14040a878 = DAT_14040a878 + (float)(int)DAT_14040a870;
    }
    *(undefined1 *)(param_1 + 0x126f) = 0;
    *(undefined4 *)(param_1 + 0x1270) = 0;
    *(undefined1 *)(param_1 + 0x1274) = 0;
    *(undefined4 *)(param_1 + 0x1278) = 0;
    DAT_14040a874 = DAT_14040a874 + 1;
    *(undefined1 *)(param_1 + 0x126e) = 0;
    *(undefined2 *)(param_1 + 0x127c) = 0;
    if (DAT_14040a878 < 147.594) {
      DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
    }
    *(undefined2 *)(param_1 + 0x127e) = 0;
    FUN_1400a906c(param_1);
  }
  if (*(short *)(param_1 + 0x16) == 0x1cd8) {
    *(undefined4 *)(param_1 + 0x17e0) = 1;
  }
  else {
    *(undefined1 *)(param_1 + 0x17d8) = 0;
  }
  if (DAT_14040a878 < 162.443) {
    DAT_14040a874 = DAT_14040a874 - DAT_14040a870;
  }
  FUN_1400c4c64(param_1);
  return;
}


