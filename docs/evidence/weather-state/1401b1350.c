void FUN_1401b1350(longlong param_1,int *param_2)

{
  int iVar1;
  uint uVar2;
  uint uVar3;
  longlong *plVar4;
  char *pcVar5;
  undefined1 local_38 [16];
  undefined8 local_28;
  undefined8 local_20;
  
  if ((*(longlong *)(param_1 + 0x128) == 0) || (*(longlong *)(param_1 + 0x130) == 0)) {
    FUN_1400999a8("Can\'t set base weather, no map loaded");
    return;
  }
  if (*param_2 == 0) {
    *param_2 = 5;
    param_2[4] = 0;
    if (*(longlong *)(param_2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  iVar1 = param_2[4];
  uVar2 = FUN_14029b208(*(undefined8 *)(param_1 + 0x128));
  *(short *)(*(longlong *)(param_1 + 0x128) + 0x90) = (short)iVar1;
  DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
  uVar3 = FUN_14029b208(*(undefined8 *)(param_1 + 0x128));
  if (uVar2 == uVar3) {
    if (0x2a < uVar2) {
      return;
    }
    if ((0x60430000000U >> ((longlong)(int)uVar2 & 0x3fU) & 1) == 0) {
      return;
    }
    DAT_14040b37c = DAT_14040b37c - ((int)DAT_14040b378 + (int)DAT_14040b380);
    FUN_1402a95e8(*(undefined8 *)(param_1 + 0x130));
    DAT_14040b37c = DAT_14040b37c + 1;
    plVar4 = (longlong *)FUN_1400a20b8();
    pcVar5 = "audio/terraform.wav";
    goto LAB_1401b1444;
  }
  if (uVar2 == 0) {
    if (iVar1 == 4) {
      if (*(short *)(*(longlong *)(param_1 + 0x128) + 0x8c) == 0) {
        return;
      }
      goto LAB_1401b140e;
    }
  }
  else {
LAB_1401b140e:
    if (((uVar2 == 4) && (iVar1 == 0)) && (*(short *)(*(longlong *)(param_1 + 0x128) + 0x8c) == 0))
    {
      return;
    }
  }
  FUN_1402a95e8(*(undefined8 *)(param_1 + 0x130));
  plVar4 = (longlong *)FUN_1400a20b8();
  pcVar5 = "audio/terraform.wav";
LAB_1401b1444:
  local_38[0] = 0;
  local_28 = 0;
  local_20 = 0xf;
  FUN_140004e60(local_38,pcVar5,0x13);
  (**(code **)(*plVar4 + 0x18))(plVar4,local_38,0,0,1,0);
  return;
}
