void FUN_1400b91e0(longlong param_1)
{
  undefined8 uVar1;
  undefined8 uVar2;
  float local_res8;
  float local_resc;
  undefined1 local_res10 [24];
  local_res8 = (*(float *)(param_1 + 0x1248) + *(float *)(param_1 + 0x1240)) * 0.5;
  local_resc = (*(float *)(param_1 + 0x124c) + *(float *)(param_1 + 0x1244)) * 0.5;
  uVar1 = FUN_14000f160(local_res10,&local_res8);
  uVar2 = FUN_1401b4bb8();
  FUN_14029f384(uVar2,uVar1);
  return;
}
