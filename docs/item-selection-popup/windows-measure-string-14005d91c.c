/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

float * FUN_14005d91c(undefined8 param_1,float *param_2,undefined8 param_3,undefined4 param_4)

{
  undefined8 ****ppppuVar1;
  undefined1 auStack_b8 [32];
  undefined4 local_98;
  float local_88;
  float local_84;
  float local_80;
  float local_7c;
  undefined1 local_78 [16];
  undefined8 local_68;
  undefined8 local_60;
  undefined8 local_58;
  undefined8 ***local_50 [2];
  undefined4 local_40;
  ulonglong local_38;
  ulonglong local_30;

  local_58 = 0xfffffffffffffffe;
  local_30 = DAT_1403fff60 ^ (ulonglong)auStack_b8;
  local_60 = 0xf;
  local_68 = 0;
  local_78[0] = 0;
  FUN_140004d38(local_78,param_3,0,0xffffffffffffffff);
  FUN_140087798(local_50,local_78);
  FUN_14006d008(&local_88);
  ppppuVar1 = local_50;
  if (7 < local_38) {
    ppppuVar1 = (undefined8 ****)local_50[0];
  }
  local_98 = param_4;
  FUN_14005d668(param_1,&local_88,ppppuVar1,local_40);
  *param_2 = local_80 - local_88;
  param_2[1] = local_7c - local_84;
  FID_conflict__Tidy(local_50,1,0);
  return param_2;
}
