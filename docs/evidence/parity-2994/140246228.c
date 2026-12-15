
longlong FUN_140246228(longlong param_1)

{
  char cVar1;
  undefined8 uVar2;
  longlong lVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  float local_28;
  float local_24;
  float local_18;
  float local_14;
  float local_10;
  float local_c;
  
  FUN_140255c84(param_1,&local_18);
  local_28 = local_18 + 0.0;
  DAT_14040b7ac = DAT_14040b7ac + 1;
  local_24 = (local_c - local_14) + 1.0 + local_14;
  uVar2 = FUN_1401b4bb8();
  lVar3 = FUN_14029f384(uVar2,&local_28);
  local_24 = (local_c - local_14) + 1.0 + local_14;
  local_28 = (local_10 - local_18) * 0.5 + local_18;
  uVar2 = FUN_1401b4bb8();
  lVar4 = FUN_14029f384(uVar2,&local_28);
  local_28 = ((local_10 - local_18) - 1.0) + local_18;
  local_24 = (local_c - local_14) + 1.0 + local_14;
  uVar2 = FUN_1401b4bb8();
  lVar5 = FUN_14029f384(uVar2,&local_28);
  DAT_14040b7ac = DAT_14040b7ac + 1;
  if (lVar4 != 0) {
    lVar6 = FUN_1400a6e70();
    cVar1 = FUN_14028e780(lVar4,*(undefined4 *)(param_1 + 0x48),*(undefined8 *)(lVar6 + 0x128),0);
    if (cVar1 != '\0') {
      return lVar4;
    }
  }
  if (lVar3 != 0) {
    lVar6 = FUN_1400a6e70();
    cVar1 = FUN_14028e780(lVar3,*(undefined4 *)(param_1 + 0x48),*(undefined8 *)(lVar6 + 0x128),0);
    if (cVar1 != '\0') {
      return lVar3;
    }
  }
  if (lVar5 != 0) {
    lVar3 = FUN_1400a6e70();
    cVar1 = FUN_14028e780(lVar5,*(undefined4 *)(param_1 + 0x48),*(undefined8 *)(lVar3 + 0x128),0);
    if (cVar1 != '\0') {
      return lVar5;
    }
  }
  return lVar4;
}

