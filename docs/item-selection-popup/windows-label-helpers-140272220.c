/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 * FUN_140272220(byte *param_1,undefined8 *param_2,char param_3)

{
  int iVar1;
  undefined8 *puVar2;
  char *pcVar3;
  undefined1 auStack_78 [32];
  undefined4 local_58;
  undefined8 local_50;
  basic_string<char,std::char_traits<char>,std::allocator<char>_> local_48;
  undefined7 uStack_47;
  undefined8 local_38;
  ulonglong local_30;
  ulonglong local_28;

  local_50 = 0xfffffffffffffffe;
  local_28 = DAT_1403fff60 ^ (ulonglong)auStack_78;
  local_58 = 0;
  if (((param_3 != '\0') && ((*param_1 & 1) == 0)) ||
     (((byte)((ushort)*(undefined2 *)(param_1 + 0x72) >> 0xb) & 1) == 0)) {
    param_2[2] = 0;
    param_2[3] = 0xf;
    param_2[2] = 0;
    puVar2 = param_2;
    if (0xf < (ulonglong)param_2[3]) {
      puVar2 = (undefined8 *)*param_2;
    }
    *(undefined1 *)puVar2 = 0;
    FUN_140004d38(param_2,param_1 + 0x10,0,0xffffffffffffffff);
    return param_2;
  }
  DAT_14040b9f0 = DAT_14040b9f0 + 1;
  local_30 = 0xf;
  local_38 = 0;
  local_48 = (basic_string<char,std::char_traits<char>,std::allocator<char>_>)0x0;
  FUN_140004e60(&local_48,&DAT_140365ea5,0);
  if ((*param_1 & 1) != 0) {
    FUN_140004e60(&local_48," Seed",5);
  }
  iVar1 = *(int *)param_1;
  if (iVar1 - 0x246U < 10) {
    pcVar3 = "Wizard Hat";
LAB_1402722d8:
    FUN_14001fda8(param_2,pcVar3,&local_48);
    if (0xf < local_30) {
      FUN_140004184(CONCAT71(uStack_47,local_48),local_30 + 1,1);
    }
    return param_2;
  }
  if (iVar1 - 0x268U < 4) {
    pcVar3 = "Cuddly Bunny";
    goto LAB_1402722d8;
  }
  if (iVar1 - 0x272U < 0x18) {
    pcVar3 = "Tangram";
    goto LAB_1402722d8;
  }
  if (iVar1 - 0x2e6U < 8) {
    pcVar3 = "Card Block";
    goto LAB_1402722d8;
  }
  if (iVar1 - 0x322U < 0xc) {
    pcVar3 = "Growsaber";
    goto LAB_1402722d8;
  }
  if ((iVar1 - 0x4eaU < 0xe) || (iVar1 - 0x10d4U < 0xc)) {
    pcVar3 = "Surgical Tool";
    goto LAB_1402722d8;
  }
  if (iVar1 - 0x81aU < 0x78) {
    pcVar3 = "Superhero Uniform";
    goto LAB_1402722d8;
  }
  if (iVar1 - 0x892U < 10) {
    pcVar3 = "Super Logo";
    goto LAB_1402722d8;
  }
  if (iVar1 - 0x8f4U < 10) {
    pcVar3 = "Fire Superpower Card";
    goto LAB_1402722d8;
  }
  if (iVar1 - 0x904U < 10) {
    pcVar3 = "Ice Superpower Card";
    goto LAB_1402722d8;
  }
  if (iVar1 - 0x910U < 10) {
    pcVar3 = "Muscle Superpower Card";
    goto LAB_1402722d8;
  }
  if (iVar1 - 0x91cU < 10) {
    pcVar3 = "Lightning Superpower Card";
    goto LAB_1402722d8;
  }
  if (iVar1 - 0xa58U < 0xc) {
    pcVar3 = "Fashionable";
  }
  else if (iVar1 - 0xa64U < 0xc) {
    pcVar3 = "Stylin\'";
  }
  else if (iVar1 - 0xa7cU < 0xc) {
    pcVar3 = "Purse";
  }
  else if (iVar1 - 0xa70U < 0xc) {
    pcVar3 = "High Heels";
  }
  else if (iVar1 - 0xafeU < 0x14) {
    pcVar3 = "Number Block";
  }
  else if (iVar1 - 0xb12U < 0x14) {
    pcVar3 = "Number";
  }
  else if (iVar1 - 0xdacU < 0xc) {
    pcVar3 = "Crayon";
  }
  else if (iVar1 - 0xd96U < 0x10) {
    pcVar3 = "Paint Bucket";
  }
  else if (iVar1 - 0x12b0U < 8) {
    pcVar3 = "Statue";
  }
  else if (iVar1 - 0x1628U < 10) {
    pcVar3 = "Command - Move";
  }
  else if (iVar1 - 0x1632U < 8) {
    pcVar3 = "Command - Basic Shot";
  }
  else if (iVar1 - 0x163aU < 8) {
    pcVar3 = "Command - Improved Shot";
  }
  else if (iVar1 - 0x1642U < 8) {
    pcVar3 = "Command - Long Shot";
  }
  else if ((iVar1 - 0x168aU < 10) || (iVar1 - 0x16acU < 10)) {
    pcVar3 = "Growmoji";
  }
  else if (iVar1 - 0x16caU < 0x14) {
    pcVar3 = "Guild Flag - Tatters";
  }
  else if (iVar1 - 0x16deU < 0x14) {
    pcVar3 = "Guild Flag - Arrow";
  }
  else if (iVar1 - 0x16f2U < 0x14) {
    pcVar3 = "Guild Flag - Wave";
  }
  else if (iVar1 - 0x1706U < 0x14) {
    pcVar3 = "Guild Flag - Peak";
  }
  else if (iVar1 - 0x171aU < 0x14) {
    pcVar3 = "Guild Flag - Shield";
  }
  else if (iVar1 - 0x1976U < 0x18) {
    pcVar3 = "Star Tool";
  }
  else {
    if (7 < iVar1 - 0x20c8U) {
      param_2[3] = 0xf;
      param_2[2] = 0;
      puVar2 = param_2;
      if (0xf < (ulonglong)param_2[3]) {
        puVar2 = (undefined8 *)*param_2;
      }
      *(undefined1 *)puVar2 = 0;
      FUN_140004e60(param_2,"WHAT!?!",7);
      goto LAB_14027242d;
    }
    pcVar3 = "Gross Mixers";
  }
  FUN_14001fda8(param_2,pcVar3,&local_48);
LAB_14027242d:
  std::basic_string<char,std::char_traits<char>,std::allocator<char>_>::
  ~basic_string<char,std::char_traits<char>,std::allocator<char>_>(&local_48);
  return param_2;
}
