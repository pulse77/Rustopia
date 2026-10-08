
int FUN_1400748a4(longlong param_1,undefined8 param_2)

{
  undefined2 uVar1;
  longlong lVar2;
  int iVar3;
  longlong local_res8;
  undefined4 local_38;
  undefined4 local_34;

  uVar1 = *(undefined2 *)(param_1 + 0x14);
  FUN_1402cbb80(&local_38,0,0x30);
  local_34 = 0;
  local_38 = 0x400;
  iVar3 = getaddrinfo(param_2,0,&local_38,&local_res8);
  lVar2 = local_res8;
  if (iVar3 == 0) {
    while ((lVar2 != 0 && (iVar3 = FUN_1400749f8(param_1,*(undefined8 *)(lVar2 + 0x20)), iVar3 == 0)
           )) {
      lVar2 = *(longlong *)(lVar2 + 0x28);
    }
    *(undefined2 *)(param_1 + 0x14) = uVar1;
    freeaddrinfo(local_res8);
    iVar3 = (lVar2 != 0) - 1;
  }
  else {
    iVar3 = -1;
  }
  return iVar3;
}
