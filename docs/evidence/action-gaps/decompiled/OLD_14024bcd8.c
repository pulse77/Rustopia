
void FUN_14024bcd8(longlong *param_1)

{
  byte bVar1;
  byte bVar2;
  bool bVar3;
  bool bVar4;
  char cVar5;
  short sVar6;
  longlong lVar7;
  undefined8 uVar8;
  float local_48;
  float local_44;
  undefined4 local_38;
  undefined4 local_34;
  
  if (*(char *)((longlong)param_1 + 0x1ad) == '\0') goto LAB_14024beea;
  lVar7 = FUN_1402461bc();
  if (lVar7 == 0) {
LAB_14024bd24:
    bVar3 = false;
  }
  else {
    sVar6 = FUN_140292ca0(lVar7);
    if (sVar6 != 0x1a5c) goto LAB_14024bd24;
    bVar3 = true;
  }
  if (lVar7 == 0) {
LAB_14024bd43:
    bVar4 = false;
  }
  else {
    sVar6 = FUN_140292ca0(lVar7);
    if (sVar6 != 0x1f10) goto LAB_14024bd43;
    bVar4 = true;
  }
  cVar5 = (**(code **)(*param_1 + 0x38))(param_1);
  if ((((cVar5 == '\0') && ((char)param_1[0x3d] == '\0')) &&
      (*(char *)((longlong)param_1 + 0x284) == '\0')) && ((*(byte *)(param_1 + 0x46) & 1) == 0)) {
    if ((*(float *)((longlong)param_1 + 0x19c) - *(float *)(param_1 + 0x35) * 0.5 <= 0.0) &&
       (*(char *)((longlong)param_1 + 0x162f) == '\0')) goto LAB_14024beea;
    if ((*(char *)((longlong)param_1 + 0x249) == '\0') && (!bVar3)) {
      lVar7 = FUN_1401b4b9c();
      lVar7 = FUN_14029a540(*(undefined8 *)(lVar7 + 8));
      if (lVar7 == 0) goto LAB_14024beea;
      lVar7 = FUN_1401b4b9c();
      lVar7 = FUN_14029a540(*(undefined8 *)(lVar7 + 8));
      if ((*(byte *)(lVar7 + 8) >> 6 & 1) == 0) goto LAB_14024beea;
    }
  }
  if ((*(byte *)((longlong)param_1 + 0x249) != 0) && (param_1[0x39] == 0)) {
    *(uint *)((longlong)param_1 + 0x1dc) = *(uint *)((longlong)param_1 + 0x1dc) | 0x100000;
  }
  lVar7 = param_1[0x379];
  if ((lVar7 != 0) &&
     (*(byte *)((longlong)param_1 + 0x249) != ((byte)((ushort)*(undefined2 *)(lVar7 + 8) >> 10) & 1)
     )) {
    *(undefined4 *)(param_1 + 0x61) = 0xe;
    bVar1 = *(byte *)(lVar7 + 10);
    bVar2 = *(byte *)(lVar7 + 0xb);
    cVar5 = FUN_1402470e0(param_1);
    if (cVar5 != '\0') {
      local_38 = (undefined4)param_1[1];
      local_34 = *(undefined4 *)((longlong)param_1 + 0xc);
      local_48 = (float)bVar1;
      local_44 = (float)bVar2;
      uVar8 = FUN_1400a6e70();
      FUN_1401aa9f8(uVar8,&local_38,&local_48,0xe,0);
    }
  }
  lVar7 = FUN_1401b4b9c();
  lVar7 = FUN_14029a540(*(undefined8 *)(lVar7 + 8));
  if (lVar7 == 0) {
LAB_14024beb9:
    if ((bVar3) || (bVar4)) {
      DAT_14040b7ac = DAT_14040b7ac + 1;
      goto LAB_14024bec9;
    }
  }
  else {
    lVar7 = FUN_1401b4b9c();
    lVar7 = FUN_14029a540(*(undefined8 *)(lVar7 + 8));
    if ((*(byte *)(lVar7 + 8) >> 6 & 1) == 0) goto LAB_14024beb9;
LAB_14024bec9:
    *(undefined1 *)((longlong)param_1 + 0x284) = 1;
  }
  FUN_140244ee0(param_1);
  if (param_1[0x39] == 0) {
    *(uint *)((longlong)param_1 + 0x1dc) = *(uint *)((longlong)param_1 + 0x1dc) | 0x80;
  }
LAB_14024beea:
  *(undefined1 *)(param_1 + 0x3d) = 0;
  *(undefined1 *)((longlong)param_1 + 0x1ad) = 0;
  DAT_14040b7b0 = DAT_14040b7b0 + 136864.0;
  return;
}


