
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 *
FUN_1401a2144(undefined8 *param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  undefined8 uVar1;
  undefined1 local_30 [16];
  undefined8 local_20;
  undefined8 local_18;

  uVar1 = 0xfffffffffffffffe;
  FUN_140019c9c();
  *param_1 = DownloadFileComponent::vftable;
  local_18 = 0xf;
  local_20 = 0;
  local_30[0] = 0;
  FUN_140004e60(local_30,"DownloadFile",0xc,param_4,uVar1);
  FUN_140019ecc(param_1,local_30);
  _DAT_14040b364 = _DAT_14040b364 - ((int)DAT_14040b360 + (int)DAT_14040b368);
  return param_1;
}
