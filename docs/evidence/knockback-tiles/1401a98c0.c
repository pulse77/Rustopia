void FUN_1401a98c0(undefined8 param_1,longlong param_2)

{
  longlong lVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  undefined1 local_48 [44];
  uint local_1c;
  uint local_18;
  
  iVar2 = (int)DAT_14040b380;
  iVar3 = (int)DAT_14040b378;
  iVar4 = DAT_14040b37c - (iVar2 + iVar3);
  DAT_14040b37c = iVar4;
  FUN_1402cbb80(local_48,0,0x38);
  local_1c = (uint)*(byte *)(param_2 + 10);
  DAT_14040b37c = iVar4 - (iVar2 + iVar3);
  local_48[0] = 7;
  local_18 = (uint)*(byte *)(param_2 + 0xb);
  lVar1 = FUN_1400a6e18();
  FUN_14028569c(4,local_48,0x38,0,*(undefined8 *)(*(longlong *)(lVar1 + 0x1010) + 0xe8),1);
  DAT_14040b380 = DAT_14040b380 + 11655.1;
  return;
}
