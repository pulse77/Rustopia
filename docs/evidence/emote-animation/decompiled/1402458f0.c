void FUN_14024588c(longlong param_1,int *param_2)
{
  ushort uVar1;
  int iVar2;
  int iVar3;
  char cVar4;
  longlong lVar5;
  undefined1 local_28 [16];
  undefined8 local_18;
  undefined8 local_10;
  if (*param_2 == 0) {
    param_2[4] = 0;
    *param_2 = 5;
    if (*(longlong *)(param_2 + 0x10) != 0) {
      FUN_14000b018();
    }
  }
  iVar2 = param_2[4];
  if (*(int *)(param_1 + 0x30c) != iVar2) {
    if (*(longlong *)(param_1 + 0x1c8) == 0) {
      if (*(int *)(param_1 + 0x30c) != -1) {
        DAT_14040b7ac = DAT_14040b7ac + 0x5a;
        iVar3 = *(int *)(param_1 + 0x30c);
        lVar5 = FUN_1401b4bb8();
        lVar5 = (longlong)iVar3 * 0x80 + *(longlong *)(lVar5 + 0x18);
        if (lVar5 != 0) {
          cVar4 = FUN_14028eff4(lVar5);
          if (cVar4 != '\0') {
            FUN_140292c44(lVar5,0x40);
          }
        }
      }
      lVar5 = FUN_1401b4bb8();
      lVar5 = (longlong)iVar2 * 0x80 + *(longlong *)(lVar5 + 0x18);
      if (lVar5 != 0) {
        FUN_140292bec(lVar5,0x40);
      }
      uVar1 = *(ushort *)(lVar5 + 4);
      lVar5 = FUN_1400a20d8();
      lVar5 = (ulonglong)uVar1 * 0x378 + *(longlong *)(lVar5 + 8);
      if (*(longlong *)(lVar5 + 0xf8) != 0) {
        local_18 = 0;
        local_10 = 0xf;
        local_28[0] = 0;
        FUN_140004d38(local_28,lVar5 + 0xe8,0,0xffffffffffffffff);
        FUN_1402448a4(param_1,local_28);
      }
    }
    *(int *)(param_1 + 0x30c) = iVar2;
  }
  return;
}
