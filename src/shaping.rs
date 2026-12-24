//! Arabic contextual shaping tables generated from UnicodeData.txt and
//! DerivedJoiningType.txt (Unicode 16). Presentation forms (U+FB50..U+FEFF)
//! give each joining letter its isolated/initial/medial/final glyph;
//! two-codepoint ligatures cover lam-alef and similar pairs.

/// Joining type codes: 0 = Dual, 1 = Right, 2 = Transparent,
/// 3 = Join_Causing, 4 = Left. Anything unlisted is Non_Joining.
pub(crate) const JOIN_RANGES: &[(u32, u32, u8)] = &[
    (0x00AD, 0x00AD, 2),
    (0x0300, 0x036F, 2),
    (0x0483, 0x0487, 2),
    (0x0488, 0x0489, 2),
    (0x0591, 0x05BD, 2),
    (0x05BF, 0x05BF, 2),
    (0x05C1, 0x05C2, 2),
    (0x05C4, 0x05C5, 2),
    (0x05C7, 0x05C9, 2),
    (0x0610, 0x061A, 2),
    (0x061C, 0x061C, 2),
    (0x0620, 0x0620, 0),
    (0x0622, 0x0625, 1),
    (0x0626, 0x0626, 0),
    (0x0627, 0x0627, 1),
    (0x0628, 0x0628, 0),
    (0x0629, 0x0629, 1),
    (0x062A, 0x062E, 0),
    (0x062F, 0x0632, 1),
    (0x0633, 0x063F, 0),
    (0x0640, 0x0640, 3),
    (0x0641, 0x0647, 0),
    (0x0648, 0x0648, 1),
    (0x0649, 0x064A, 0),
    (0x064B, 0x065F, 2),
    (0x066E, 0x066F, 0),
    (0x0670, 0x0670, 2),
    (0x0671, 0x0673, 1),
    (0x0675, 0x0677, 1),
    (0x0678, 0x0687, 0),
    (0x0688, 0x0699, 1),
    (0x069A, 0x06BF, 0),
    (0x06C0, 0x06C0, 1),
    (0x06C1, 0x06C2, 0),
    (0x06C3, 0x06CB, 1),
    (0x06CC, 0x06CC, 0),
    (0x06CD, 0x06CD, 1),
    (0x06CE, 0x06CE, 0),
    (0x06CF, 0x06CF, 1),
    (0x06D0, 0x06D1, 0),
    (0x06D2, 0x06D3, 1),
    (0x06D5, 0x06D5, 1),
    (0x06D6, 0x06DC, 2),
    (0x06DF, 0x06E4, 2),
    (0x06E7, 0x06E8, 2),
    (0x06EA, 0x06ED, 2),
    (0x06EE, 0x06EF, 1),
    (0x06FA, 0x06FC, 0),
    (0x06FF, 0x06FF, 0),
    (0x070F, 0x070F, 2),
    (0x0710, 0x0710, 1),
    (0x0711, 0x0711, 2),
    (0x0712, 0x0714, 0),
    (0x0715, 0x0719, 1),
    (0x071A, 0x071D, 0),
    (0x071E, 0x071E, 1),
    (0x071F, 0x0727, 0),
    (0x0728, 0x0728, 1),
    (0x0729, 0x0729, 0),
    (0x072A, 0x072A, 1),
    (0x072B, 0x072B, 0),
    (0x072C, 0x072C, 1),
    (0x072D, 0x072E, 0),
    (0x072F, 0x072F, 1),
    (0x0730, 0x074A, 2),
    (0x074D, 0x074D, 1),
    (0x074E, 0x0758, 0),
    (0x0759, 0x075B, 1),
    (0x075C, 0x076A, 0),
    (0x076B, 0x076C, 1),
    (0x076D, 0x0770, 0),
    (0x0771, 0x0771, 1),
    (0x0772, 0x0772, 0),
    (0x0773, 0x0774, 1),
    (0x0775, 0x0777, 0),
    (0x0778, 0x0779, 1),
    (0x077A, 0x077F, 0),
    (0x07A6, 0x07B0, 2),
    (0x07CA, 0x07EA, 0),
    (0x07EB, 0x07F3, 2),
    (0x07FA, 0x07FA, 3),
    (0x07FD, 0x07FD, 2),
    (0x0816, 0x0819, 2),
    (0x081B, 0x0823, 2),
    (0x0825, 0x0827, 2),
    (0x0829, 0x082D, 2),
    (0x0840, 0x0840, 1),
    (0x0841, 0x0845, 0),
    (0x0846, 0x0847, 1),
    (0x0848, 0x0848, 0),
    (0x0849, 0x0849, 1),
    (0x084A, 0x0853, 0),
    (0x0854, 0x0854, 1),
    (0x0855, 0x0855, 0),
    (0x0856, 0x0858, 1),
    (0x0859, 0x085B, 2),
    (0x0860, 0x0860, 0),
    (0x0862, 0x0865, 0),
    (0x0867, 0x0867, 1),
    (0x0868, 0x0868, 0),
    (0x0869, 0x086A, 1),
    (0x0870, 0x0882, 1),
    (0x0883, 0x0885, 3),
    (0x0886, 0x0886, 0),
    (0x0889, 0x088D, 0),
    (0x088E, 0x088E, 1),
    (0x088F, 0x088F, 0),
    (0x0897, 0x089F, 2),
    (0x08A0, 0x08A9, 0),
    (0x08AA, 0x08AC, 1),
    (0x08AE, 0x08AE, 1),
    (0x08AF, 0x08B0, 0),
    (0x08B1, 0x08B2, 1),
    (0x08B3, 0x08B8, 0),
    (0x08B9, 0x08B9, 1),
    (0x08BA, 0x08C8, 0),
    (0x08CA, 0x08E1, 2),
    (0x08E3, 0x0902, 2),
    (0x093A, 0x093A, 2),
    (0x093C, 0x093C, 2),
    (0x0941, 0x0948, 2),
    (0x094D, 0x094D, 2),
    (0x0951, 0x0957, 2),
    (0x0962, 0x0963, 2),
    (0x0981, 0x0981, 2),
    (0x09BC, 0x09BC, 2),
    (0x09C1, 0x09C4, 2),
    (0x09CD, 0x09CD, 2),
    (0x09E2, 0x09E3, 2),
    (0x09FE, 0x09FE, 2),
    (0x0A01, 0x0A02, 2),
    (0x0A3C, 0x0A3C, 2),
    (0x0A41, 0x0A42, 2),
    (0x0A47, 0x0A48, 2),
    (0x0A4B, 0x0A4D, 2),
    (0x0A51, 0x0A51, 2),
    (0x0A70, 0x0A71, 2),
    (0x0A75, 0x0A75, 2),
    (0x0A81, 0x0A82, 2),
    (0x0ABC, 0x0ABC, 2),
    (0x0AC1, 0x0AC5, 2),
    (0x0AC7, 0x0AC8, 2),
    (0x0ACD, 0x0ACD, 2),
    (0x0AE2, 0x0AE3, 2),
    (0x0AFA, 0x0AFF, 2),
    (0x0B01, 0x0B01, 2),
    (0x0B3C, 0x0B3C, 2),
    (0x0B3F, 0x0B3F, 2),
    (0x0B41, 0x0B44, 2),
    (0x0B4D, 0x0B4D, 2),
    (0x0B53, 0x0B56, 2),
    (0x0B62, 0x0B63, 2),
    (0x0B82, 0x0B82, 2),
    (0x0BC0, 0x0BC0, 2),
    (0x0BCD, 0x0BCD, 2),
    (0x0C00, 0x0C00, 2),
    (0x0C04, 0x0C04, 2),
    (0x0C3C, 0x0C3C, 2),
    (0x0C3E, 0x0C40, 2),
    (0x0C46, 0x0C48, 2),
    (0x0C4A, 0x0C4D, 2),
    (0x0C55, 0x0C56, 2),
    (0x0C62, 0x0C63, 2),
    (0x0C81, 0x0C81, 2),
    (0x0CBC, 0x0CBC, 2),
    (0x0CBF, 0x0CBF, 2),
    (0x0CC6, 0x0CC6, 2),
    (0x0CCC, 0x0CCD, 2),
    (0x0CE2, 0x0CE3, 2),
    (0x0D00, 0x0D01, 2),
    (0x0D3B, 0x0D3C, 2),
    (0x0D41, 0x0D44, 2),
    (0x0D4D, 0x0D4D, 2),
    (0x0D62, 0x0D63, 2),
    (0x0D81, 0x0D81, 2),
    (0x0DCA, 0x0DCA, 2),
    (0x0DD2, 0x0DD4, 2),
    (0x0DD6, 0x0DD6, 2),
    (0x0E31, 0x0E31, 2),
    (0x0E34, 0x0E3A, 2),
    (0x0E47, 0x0E4E, 2),
    (0x0EB1, 0x0EB1, 2),
    (0x0EB4, 0x0EBC, 2),
    (0x0EC8, 0x0ECE, 2),
    (0x0F18, 0x0F19, 2),
    (0x0F35, 0x0F35, 2),
    (0x0F37, 0x0F37, 2),
    (0x0F39, 0x0F39, 2),
    (0x0F71, 0x0F7E, 2),
    (0x0F80, 0x0F84, 2),
    (0x0F86, 0x0F87, 2),
    (0x0F8D, 0x0F97, 2),
    (0x0F99, 0x0FBC, 2),
    (0x0FC6, 0x0FC6, 2),
    (0x101FD, 0x101FD, 2),
    (0x102D, 0x1030, 2),
    (0x102E0, 0x102E0, 2),
    (0x1032, 0x1037, 2),
    (0x10376, 0x1037A, 2),
    (0x1039, 0x103A, 2),
    (0x103D, 0x103E, 2),
    (0x1058, 0x1059, 2),
    (0x105E, 0x1060, 2),
    (0x1071, 0x1074, 2),
    (0x1082, 0x1082, 2),
    (0x1085, 0x1086, 2),
    (0x108D, 0x108D, 2),
    (0x109D, 0x109D, 2),
    (0x10A01, 0x10A03, 2),
    (0x10A05, 0x10A06, 2),
    (0x10A0C, 0x10A0F, 2),
    (0x10A38, 0x10A3A, 2),
    (0x10A3F, 0x10A3F, 2),
    (0x10AC0, 0x10AC4, 0),
    (0x10AC5, 0x10AC5, 1),
    (0x10AC7, 0x10AC7, 1),
    (0x10AC9, 0x10ACA, 1),
    (0x10ACD, 0x10ACD, 4),
    (0x10ACE, 0x10AD2, 1),
    (0x10AD3, 0x10AD6, 0),
    (0x10AD7, 0x10AD7, 4),
    (0x10AD8, 0x10ADC, 0),
    (0x10ADD, 0x10ADD, 1),
    (0x10ADE, 0x10AE0, 0),
    (0x10AE1, 0x10AE1, 1),
    (0x10AE4, 0x10AE4, 1),
    (0x10AE5, 0x10AE6, 2),
    (0x10AEB, 0x10AEE, 0),
    (0x10AEF, 0x10AEF, 1),
    (0x10B80, 0x10B80, 0),
    (0x10B81, 0x10B81, 1),
    (0x10B82, 0x10B82, 0),
    (0x10B83, 0x10B85, 1),
    (0x10B86, 0x10B88, 0),
    (0x10B89, 0x10B89, 1),
    (0x10B8A, 0x10B8B, 0),
    (0x10B8C, 0x10B8C, 1),
    (0x10B8D, 0x10B8D, 0),
    (0x10B8E, 0x10B8F, 1),
    (0x10B90, 0x10B90, 0),
    (0x10B91, 0x10B91, 1),
    (0x10BA9, 0x10BAC, 1),
    (0x10BAD, 0x10BAE, 0),
    (0x10D00, 0x10D00, 4),
    (0x10D01, 0x10D21, 0),
    (0x10D22, 0x10D22, 1),
    (0x10D23, 0x10D23, 0),
    (0x10D24, 0x10D27, 2),
    (0x10D69, 0x10D6D, 2),
    (0x10EAB, 0x10EAC, 2),
    (0x10EC2, 0x10EC2, 1),
    (0x10EC3, 0x10EC4, 0),
    (0x10EC6, 0x10EC7, 0),
    (0x10ECB, 0x10ECF, 2),
    (0x10ED9, 0x10EEE, 4),
    (0x10EF0, 0x10EFF, 2),
    (0x10F30, 0x10F32, 0),
    (0x10F33, 0x10F33, 1),
    (0x10F34, 0x10F44, 0),
    (0x10F46, 0x10F50, 2),
    (0x10F51, 0x10F53, 0),
    (0x10F54, 0x10F54, 1),
    (0x10F70, 0x10F73, 0),
    (0x10F74, 0x10F75, 1),
    (0x10F76, 0x10F81, 0),
    (0x10F82, 0x10F85, 2),
    (0x10FB0, 0x10FB0, 0),
    (0x10FB2, 0x10FB3, 0),
    (0x10FB4, 0x10FB6, 1),
    (0x10FB8, 0x10FB8, 0),
    (0x10FB9, 0x10FBA, 1),
    (0x10FBB, 0x10FBC, 0),
    (0x10FBD, 0x10FBD, 1),
    (0x10FBE, 0x10FBF, 0),
    (0x10FC1, 0x10FC1, 0),
    (0x10FC2, 0x10FC3, 1),
    (0x10FC4, 0x10FC4, 0),
    (0x10FC9, 0x10FC9, 1),
    (0x10FCA, 0x10FCA, 0),
    (0x10FCB, 0x10FCB, 4),
    (0x11001, 0x11001, 2),
    (0x11038, 0x11046, 2),
    (0x11070, 0x11070, 2),
    (0x11073, 0x11074, 2),
    (0x1107F, 0x11081, 2),
    (0x110B3, 0x110B6, 2),
    (0x110B9, 0x110BA, 2),
    (0x110C2, 0x110C2, 2),
    (0x11100, 0x11102, 2),
    (0x11127, 0x1112B, 2),
    (0x1112D, 0x11134, 2),
    (0x11173, 0x11173, 2),
    (0x11180, 0x11181, 2),
    (0x111B6, 0x111BE, 2),
    (0x111C9, 0x111CC, 2),
    (0x111CF, 0x111CF, 2),
    (0x1122F, 0x11231, 2),
    (0x11234, 0x11234, 2),
    (0x11236, 0x11237, 2),
    (0x1123E, 0x1123E, 2),
    (0x11241, 0x11241, 2),
    (0x112DF, 0x112DF, 2),
    (0x112E3, 0x112EA, 2),
    (0x11300, 0x11301, 2),
    (0x1133B, 0x1133C, 2),
    (0x11340, 0x11340, 2),
    (0x11366, 0x1136C, 2),
    (0x11370, 0x11374, 2),
    (0x113BB, 0x113C0, 2),
    (0x113CE, 0x113CE, 2),
    (0x113D0, 0x113D0, 2),
    (0x113D2, 0x113D2, 2),
    (0x113E1, 0x113E2, 2),
    (0x11438, 0x1143F, 2),
    (0x11442, 0x11444, 2),
    (0x11446, 0x11446, 2),
    (0x1145E, 0x1145E, 2),
    (0x114B3, 0x114B8, 2),
    (0x114BA, 0x114BA, 2),
    (0x114BF, 0x114C0, 2),
    (0x114C2, 0x114C3, 2),
    (0x115B2, 0x115B5, 2),
    (0x115BC, 0x115BD, 2),
    (0x115BF, 0x115C0, 2),
    (0x115DC, 0x115DD, 2),
    (0x11633, 0x1163A, 2),
    (0x1163D, 0x1163D, 2),
    (0x1163F, 0x11640, 2),
    (0x116AB, 0x116AB, 2),
    (0x116AD, 0x116AD, 2),
    (0x116B0, 0x116B5, 2),
    (0x116B7, 0x116B7, 2),
    (0x1171D, 0x1171D, 2),
    (0x1171F, 0x1171F, 2),
    (0x11722, 0x11725, 2),
    (0x11727, 0x1172B, 2),
    (0x1182F, 0x11837, 2),
    (0x11839, 0x1183A, 2),
    (0x1193B, 0x1193C, 2),
    (0x1193E, 0x1193E, 2),
    (0x11943, 0x11943, 2),
    (0x119D4, 0x119D7, 2),
    (0x119DA, 0x119DB, 2),
    (0x119E0, 0x119E0, 2),
    (0x11A01, 0x11A0A, 2),
    (0x11A33, 0x11A38, 2),
    (0x11A3B, 0x11A3E, 2),
    (0x11A47, 0x11A47, 2),
    (0x11A51, 0x11A56, 2),
    (0x11A59, 0x11A5B, 2),
    (0x11A8A, 0x11A96, 2),
    (0x11A98, 0x11A99, 2),
    (0x11B60, 0x11B60, 2),
    (0x11B62, 0x11B64, 2),
    (0x11B66, 0x11B66, 2),
    (0x11C30, 0x11C36, 2),
    (0x11C38, 0x11C3D, 2),
    (0x11C3F, 0x11C3F, 2),
    (0x11C92, 0x11CA7, 2),
    (0x11CAA, 0x11CB0, 2),
    (0x11CB2, 0x11CB3, 2),
    (0x11CB5, 0x11CB6, 2),
    (0x11D31, 0x11D36, 2),
    (0x11D3A, 0x11D3A, 2),
    (0x11D3C, 0x11D3D, 2),
    (0x11D3F, 0x11D45, 2),
    (0x11D47, 0x11D47, 2),
    (0x11D90, 0x11D91, 2),
    (0x11D95, 0x11D95, 2),
    (0x11D97, 0x11D97, 2),
    (0x11DF0, 0x11DF0, 2),
    (0x11EF3, 0x11EF4, 2),
    (0x11F00, 0x11F01, 2),
    (0x11F36, 0x11F3A, 2),
    (0x11F40, 0x11F40, 2),
    (0x11F42, 0x11F42, 2),
    (0x11F5A, 0x11F5A, 2),
    (0x13430, 0x1343F, 2),
    (0x13440, 0x13440, 2),
    (0x13447, 0x13455, 2),
    (0x135D, 0x135F, 2),
    (0x1611E, 0x16129, 2),
    (0x1612D, 0x1612F, 2),
    (0x16AF0, 0x16AF4, 2),
    (0x16B30, 0x16B36, 2),
    (0x16F4F, 0x16F4F, 2),
    (0x16F8F, 0x16F92, 2),
    (0x16FE4, 0x16FE4, 2),
    (0x1712, 0x1714, 2),
    (0x1732, 0x1733, 2),
    (0x1752, 0x1753, 2),
    (0x1772, 0x1773, 2),
    (0x17B4, 0x17B5, 2),
    (0x17B7, 0x17BD, 2),
    (0x17C6, 0x17C6, 2),
    (0x17C9, 0x17D3, 2),
    (0x17DD, 0x17DD, 2),
    (0x1807, 0x1807, 0),
    (0x180A, 0x180A, 3),
    (0x180B, 0x180D, 2),
    (0x180F, 0x180F, 2),
    (0x1820, 0x1842, 0),
    (0x1843, 0x1843, 0),
    (0x1844, 0x1878, 0),
    (0x1885, 0x1886, 2),
    (0x1887, 0x18A8, 0),
    (0x18A9, 0x18A9, 2),
    (0x18AA, 0x18AA, 0),
    (0x1920, 0x1922, 2),
    (0x1927, 0x1928, 2),
    (0x1932, 0x1932, 2),
    (0x1939, 0x193B, 2),
    (0x1A17, 0x1A18, 2),
    (0x1A1B, 0x1A1B, 2),
    (0x1A56, 0x1A56, 2),
    (0x1A58, 0x1A5E, 2),
    (0x1A60, 0x1A60, 2),
    (0x1A62, 0x1A62, 2),
    (0x1A65, 0x1A6C, 2),
    (0x1A73, 0x1A7C, 2),
    (0x1A7F, 0x1A7F, 2),
    (0x1AB0, 0x1ABD, 2),
    (0x1ABE, 0x1ABE, 2),
    (0x1ABF, 0x1AF0, 2),
    (0x1B00, 0x1B03, 2),
    (0x1B34, 0x1B34, 2),
    (0x1B36, 0x1B3A, 2),
    (0x1B3C, 0x1B3C, 2),
    (0x1B42, 0x1B42, 2),
    (0x1B6B, 0x1B73, 2),
    (0x1B80, 0x1B81, 2),
    (0x1BA2, 0x1BA5, 2),
    (0x1BA8, 0x1BA9, 2),
    (0x1BAB, 0x1BAD, 2),
    (0x1BC9D, 0x1BC9E, 2),
    (0x1BCA0, 0x1BCA3, 2),
    (0x1BE6, 0x1BE6, 2),
    (0x1BE8, 0x1BE9, 2),
    (0x1BED, 0x1BED, 2),
    (0x1BEF, 0x1BF1, 2),
    (0x1C2C, 0x1C33, 2),
    (0x1C36, 0x1C37, 2),
    (0x1CD0, 0x1CD2, 2),
    (0x1CD4, 0x1CE0, 2),
    (0x1CE2, 0x1CE8, 2),
    (0x1CED, 0x1CED, 2),
    (0x1CF00, 0x1CF2D, 2),
    (0x1CF30, 0x1CF46, 2),
    (0x1CF4, 0x1CF4, 2),
    (0x1CF8, 0x1CF9, 2),
    (0x1D127, 0x1D128, 2),
    (0x1D167, 0x1D169, 2),
    (0x1D173, 0x1D17A, 2),
    (0x1D17B, 0x1D182, 2),
    (0x1D185, 0x1D18B, 2),
    (0x1D1AA, 0x1D1AD, 2),
    (0x1D242, 0x1D244, 2),
    (0x1D25B, 0x1D25C, 2),
    (0x1DA00, 0x1DA36, 2),
    (0x1DA3B, 0x1DA6C, 2),
    (0x1DA75, 0x1DA75, 2),
    (0x1DA84, 0x1DA84, 2),
    (0x1DA9B, 0x1DA9F, 2),
    (0x1DAA1, 0x1DAAF, 2),
    (0x1DC0, 0x1DFF, 2),
    (0x1E000, 0x1E006, 2),
    (0x1E008, 0x1E018, 2),
    (0x1E01B, 0x1E021, 2),
    (0x1E023, 0x1E024, 2),
    (0x1E026, 0x1E02A, 2),
    (0x1E08F, 0x1E08F, 2),
    (0x1E130, 0x1E136, 2),
    (0x1E2AE, 0x1E2AE, 2),
    (0x1E2EC, 0x1E2EF, 2),
    (0x1E4EC, 0x1E4EF, 2),
    (0x1E5EE, 0x1E5EF, 2),
    (0x1E6E3, 0x1E6E3, 2),
    (0x1E6E6, 0x1E6E6, 2),
    (0x1E6EE, 0x1E6EF, 2),
    (0x1E6F5, 0x1E6F5, 2),
    (0x1E8D0, 0x1E8D6, 2),
    (0x1E900, 0x1E943, 0),
    (0x1E944, 0x1E94A, 2),
    (0x1E94B, 0x1E94B, 2),
    (0x200B, 0x200B, 2),
    (0x200D, 0x200D, 3),
    (0x200E, 0x200F, 2),
    (0x202A, 0x202E, 2),
    (0x2060, 0x2064, 2),
    (0x206A, 0x206F, 2),
    (0x20D0, 0x20DC, 2),
    (0x20DD, 0x20E0, 2),
    (0x20E1, 0x20E1, 2),
    (0x20E2, 0x20E4, 2),
    (0x20E5, 0x20F0, 2),
    (0x2CEF, 0x2CF1, 2),
    (0x2D7F, 0x2D7F, 2),
    (0x2DE0, 0x2DFF, 2),
    (0x302A, 0x302D, 2),
    (0x3099, 0x309A, 2),
    (0xA66F, 0xA66F, 2),
    (0xA670, 0xA672, 2),
    (0xA674, 0xA67D, 2),
    (0xA69E, 0xA69F, 2),
    (0xA6F0, 0xA6F1, 2),
    (0xA802, 0xA802, 2),
    (0xA806, 0xA806, 2),
    (0xA80B, 0xA80B, 2),
    (0xA825, 0xA826, 2),
    (0xA82C, 0xA82C, 2),
    (0xA840, 0xA871, 0),
    (0xA872, 0xA872, 4),
    (0xA8C4, 0xA8C5, 2),
    (0xA8E0, 0xA8F1, 2),
    (0xA8FF, 0xA8FF, 2),
    (0xA926, 0xA92D, 2),
    (0xA947, 0xA951, 2),
    (0xA980, 0xA982, 2),
    (0xA9B3, 0xA9B3, 2),
    (0xA9B6, 0xA9B9, 2),
    (0xA9BC, 0xA9BD, 2),
    (0xA9E5, 0xA9E5, 2),
    (0xAA29, 0xAA2E, 2),
    (0xAA31, 0xAA32, 2),
    (0xAA35, 0xAA36, 2),
    (0xAA43, 0xAA43, 2),
    (0xAA4C, 0xAA4C, 2),
    (0xAA7C, 0xAA7C, 2),
    (0xAAB0, 0xAAB0, 2),
    (0xAAB2, 0xAAB4, 2),
    (0xAAB7, 0xAAB8, 2),
    (0xAABE, 0xAABF, 2),
    (0xAAC1, 0xAAC1, 2),
    (0xAAEC, 0xAAED, 2),
    (0xAAF6, 0xAAF6, 2),
    (0xABE5, 0xABE5, 2),
    (0xABE8, 0xABE8, 2),
    (0xABED, 0xABED, 2),
    (0xE0001, 0xE0001, 2),
    (0xE0020, 0xE007F, 2),
    (0xE0100, 0xE01EF, 2),
    (0xFB1E, 0xFB1E, 2),
    (0xFE00, 0xFE0F, 2),
    (0xFE20, 0xFE2F, 2),
    (0xFEFF, 0xFEFF, 2),
    (0xFFF9, 0xFFFB, 2),
];

/// (base, isolated, final, initial, medial); 0 = no form.
const FORMS: &[(u32, u32, u32, u32, u32)] = &[
    (0x0621, 0xFE80, 0x0, 0x0, 0x0),
    (0x0622, 0xFE81, 0xFE82, 0x0, 0x0),
    (0x0623, 0xFE83, 0xFE84, 0x0, 0x0),
    (0x0624, 0xFE85, 0xFE86, 0x0, 0x0),
    (0x0625, 0xFE87, 0xFE88, 0x0, 0x0),
    (0x0626, 0xFE89, 0xFE8A, 0xFE8B, 0xFE8C),
    (0x0627, 0xFE8D, 0xFE8E, 0x0, 0x0),
    (0x0628, 0xFE8F, 0xFE90, 0xFE91, 0xFE92),
    (0x0629, 0xFE93, 0xFE94, 0x0, 0x0),
    (0x062A, 0xFE95, 0xFE96, 0xFE97, 0xFE98),
    (0x062B, 0xFE99, 0xFE9A, 0xFE9B, 0xFE9C),
    (0x062C, 0xFE9D, 0xFE9E, 0xFE9F, 0xFEA0),
    (0x062D, 0xFEA1, 0xFEA2, 0xFEA3, 0xFEA4),
    (0x062E, 0xFEA5, 0xFEA6, 0xFEA7, 0xFEA8),
    (0x062F, 0xFEA9, 0xFEAA, 0x0, 0x0),
    (0x0630, 0xFEAB, 0xFEAC, 0x0, 0x0),
    (0x0631, 0xFEAD, 0xFEAE, 0x0, 0x0),
    (0x0632, 0xFEAF, 0xFEB0, 0x0, 0x0),
    (0x0633, 0xFEB1, 0xFEB2, 0xFEB3, 0xFEB4),
    (0x0634, 0xFEB5, 0xFEB6, 0xFEB7, 0xFEB8),
    (0x0635, 0xFEB9, 0xFEBA, 0xFEBB, 0xFEBC),
    (0x0636, 0xFEBD, 0xFEBE, 0xFEBF, 0xFEC0),
    (0x0637, 0xFEC1, 0xFEC2, 0xFEC3, 0xFEC4),
    (0x0638, 0xFEC5, 0xFEC6, 0xFEC7, 0xFEC8),
    (0x0639, 0xFEC9, 0xFECA, 0xFECB, 0xFECC),
    (0x063A, 0xFECD, 0xFECE, 0xFECF, 0xFED0),
    (0x0641, 0xFED1, 0xFED2, 0xFED3, 0xFED4),
    (0x0642, 0xFED5, 0xFED6, 0xFED7, 0xFED8),
    (0x0643, 0xFED9, 0xFEDA, 0xFEDB, 0xFEDC),
    (0x0644, 0xFEDD, 0xFEDE, 0xFEDF, 0xFEE0),
    (0x0645, 0xFEE1, 0xFEE2, 0xFEE3, 0xFEE4),
    (0x0646, 0xFEE5, 0xFEE6, 0xFEE7, 0xFEE8),
    (0x0647, 0xFEE9, 0xFEEA, 0xFEEB, 0xFEEC),
    (0x0648, 0xFEED, 0xFEEE, 0x0, 0x0),
    (0x0649, 0xFEEF, 0xFEF0, 0xFBE8, 0xFBE9),
    (0x064A, 0xFEF1, 0xFEF2, 0xFEF3, 0xFEF4),
    (0x0671, 0xFB50, 0xFB51, 0x0, 0x0),
    (0x0677, 0xFBDD, 0x0, 0x0, 0x0),
    (0x0679, 0xFB66, 0xFB67, 0xFB68, 0xFB69),
    (0x067A, 0xFB5E, 0xFB5F, 0xFB60, 0xFB61),
    (0x067B, 0xFB52, 0xFB53, 0xFB54, 0xFB55),
    (0x067E, 0xFB56, 0xFB57, 0xFB58, 0xFB59),
    (0x067F, 0xFB62, 0xFB63, 0xFB64, 0xFB65),
    (0x0680, 0xFB5A, 0xFB5B, 0xFB5C, 0xFB5D),
    (0x0683, 0xFB76, 0xFB77, 0xFB78, 0xFB79),
    (0x0684, 0xFB72, 0xFB73, 0xFB74, 0xFB75),
    (0x0686, 0xFB7A, 0xFB7B, 0xFB7C, 0xFB7D),
    (0x0687, 0xFB7E, 0xFB7F, 0xFB80, 0xFB81),
    (0x0688, 0xFB88, 0xFB89, 0x0, 0x0),
    (0x068C, 0xFB84, 0xFB85, 0x0, 0x0),
    (0x068D, 0xFB82, 0xFB83, 0x0, 0x0),
    (0x068E, 0xFB86, 0xFB87, 0x0, 0x0),
    (0x0691, 0xFB8C, 0xFB8D, 0x0, 0x0),
    (0x0698, 0xFB8A, 0xFB8B, 0x0, 0x0),
    (0x06A4, 0xFB6A, 0xFB6B, 0xFB6C, 0xFB6D),
    (0x06A6, 0xFB6E, 0xFB6F, 0xFB70, 0xFB71),
    (0x06A9, 0xFB8E, 0xFB8F, 0xFB90, 0xFB91),
    (0x06AD, 0xFBD3, 0xFBD4, 0xFBD5, 0xFBD6),
    (0x06AF, 0xFB92, 0xFB93, 0xFB94, 0xFB95),
    (0x06B1, 0xFB9A, 0xFB9B, 0xFB9C, 0xFB9D),
    (0x06B3, 0xFB96, 0xFB97, 0xFB98, 0xFB99),
    (0x06BA, 0xFB9E, 0xFB9F, 0x0, 0x0),
    (0x06BB, 0xFBA0, 0xFBA1, 0xFBA2, 0xFBA3),
    (0x06BE, 0xFBAA, 0xFBAB, 0xFBAC, 0xFBAD),
    (0x06C0, 0xFBA4, 0xFBA5, 0x0, 0x0),
    (0x06C1, 0xFBA6, 0xFBA7, 0xFBA8, 0xFBA9),
    (0x06C5, 0xFBE0, 0xFBE1, 0x0, 0x0),
    (0x06C6, 0xFBD9, 0xFBDA, 0x0, 0x0),
    (0x06C7, 0xFBD7, 0xFBD8, 0x0, 0x0),
    (0x06C8, 0xFBDB, 0xFBDC, 0x0, 0x0),
    (0x06C9, 0xFBE2, 0xFBE3, 0x0, 0x0),
    (0x06CB, 0xFBDE, 0xFBDF, 0x0, 0x0),
    (0x06CC, 0xFBFC, 0xFBFD, 0xFBFE, 0xFBFF),
    (0x06D0, 0xFBE4, 0xFBE5, 0xFBE6, 0xFBE7),
    (0x06D2, 0xFBAE, 0xFBAF, 0x0, 0x0),
    (0x06D3, 0xFBB0, 0xFBB1, 0x0, 0x0),
];

/// (first, second, isolated, final) ligature pairs.
const LIGATURES: &[(u32, u32, u32, u32)] = &[
    (0x0644, 0x0622, 0xFEF5, 0xFEF6),
    (0x0644, 0x0623, 0xFEF7, 0xFEF8),
    (0x0644, 0x0625, 0xFEF9, 0xFEFA),
    (0x0644, 0x0627, 0xFEFB, 0xFEFC),
];

/// Returns the joining-type code for `c`, or `None` for Non_Joining.
fn join_type(c: char) -> Option<u8> {
    let cp = c as u32;
    JOIN_RANGES
        .binary_search_by(|&(lo, hi, _)| {
            if cp < lo {
                std::cmp::Ordering::Greater
            } else if cp > hi {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .ok()
        .map(|i| JOIN_RANGES[i].2)
}

/// Whether `c` can connect to the logically preceding character.
fn joins_back(c: char) -> bool {
    matches!(join_type(c), Some(0 | 1 | 3))
}

/// Whether `c` can connect to the logically following character.
fn joins_forward(c: char) -> bool {
    matches!(join_type(c), Some(0 | 3 | 4))
}

fn form_of(base: char) -> (u32, u32, u32, u32) {
    let cp = base as u32;
    FORMS
        .binary_search_by_key(&cp, |&(b, _, _, _, _)| b)
        .ok()
        .map(|i| {
            let (_, iso, fin, ini, med) = FORMS[i];
            (iso, fin, ini, med)
        })
        .unwrap_or((0, 0, 0, 0))
}

/// One display cluster: a base character plus its combining marks, or a
/// run of decimal digits kept in logical order.
struct Cluster {
    chars: Vec<char>,
    /// Base char for form lookup; `None` for consumed ligature halves.
    joiner: Option<char>,
    /// Effective joining capability toward the previous/next cluster.
    join_back: bool,
    join_fwd: bool,
}

fn is_arabic_block(c: char) -> bool {
    matches!(c,
        '\u{0600}'..='\u{06FF}'
        | '\u{0750}'..='\u{077F}'
        | '\u{0870}'..='\u{089F}'
        | '\u{08A0}'..='\u{08FF}')
}

fn is_decimal(c: char) -> bool {
    matches!(c,
        '\u{0660}'..='\u{0669}'
        | '\u{06F0}'..='\u{06F9}'
        | '\u{08E6}'..='\u{08EF}'
        | '\u{10D30}'..='\u{10D39}')
}

/// Finds a two-character ligature for `(a, b)`; returns (isolated, final).
fn ligature(a: char, b: char) -> Option<(u32, u32)> {
    let key = (a as u32, b as u32);
    LIGATURES
        .binary_search_by_key(&key, |&(x, y, _, _)| (x, y))
        .ok()
        .map(|i| (LIGATURES[i].2, LIGATURES[i].3))
}

fn cluster(c: char) -> Cluster {
    Cluster {
        chars: vec![c],
        joiner: Some(c),
        join_back: joins_back(c),
        join_fwd: joins_forward(c),
    }
}

/// Reorders one maximal Arabic run into visual order with contextual forms.
fn shape_run(run: &[char], out: &mut String) {
    // Split into clusters: each non-transparent char starts one; transparent
    // marks attach to the cluster before them.
    let mut clusters: Vec<Cluster> = Vec::new();
    for &c in run {
        let transparent = join_type(c) == Some(2);
        match clusters.last_mut() {
            Some(cl) if transparent => cl.chars.push(c),
            _ => clusters.push(cluster(c)),
        }
    }
    // Merge consecutive decimal-digit clusters so numbers stay LTR.
    fn pure_digits(cl: &Cluster) -> bool {
        cl.joiner.is_some_and(is_decimal)
            && !cl.join_back
            && !cl.join_fwd
            && cl.chars.iter().all(|&c| is_decimal(c))
    }
    let mut merged: Vec<Cluster> = Vec::with_capacity(clusters.len());
    for cl in clusters {
        match merged.last_mut() {
            Some(prev) if pure_digits(prev) && pure_digits(&cl) => {
                prev.chars.extend(cl.chars);
            }
            _ => merged.push(cl),
        }
    }
    let mut clusters = merged;

    // Ligate adjacent pairs first so context sees the merged glyph.
    // `dead[i]` marks a cluster consumed as the second half of a ligature.
    let n = clusters.len();
    let mut dead = vec![false; n];
    let mut lig_form = vec![0u32; n]; // presentation form replacing chars[0]
    for i in 0..n.saturating_sub(1) {
        if dead[i] {
            continue;
        }
        let (Some(a), Some(b)) = (clusters[i].joiner, clusters[i + 1].joiner) else {
            continue;
        };
        if !clusters[i].join_fwd || !clusters[i + 1].join_back {
            continue;
        }
        let Some((iso, fin)) = ligature(a, b) else {
            continue;
        };
        if iso == 0 && fin == 0 {
            continue;
        }
        // The final ligature form applies when the first letter also joins
        // to the preceding cluster; otherwise the isolated form does.
        let prev = (0..i).rev().find(|&j| !dead[j] && clusters[j].joiner.is_some());
        let joined_back = prev.is_some_and(|j| clusters[i].join_back && clusters[j].join_fwd);
        lig_form[i] = if joined_back { fin } else { iso };
        if lig_form[i] == 0 {
            lig_form[i] = if fin != 0 { fin } else { iso };
        }
        // The consumed cluster keeps only its marks, appended to the ligature.
        let tail = std::mem::take(&mut clusters[i + 1].chars);
        clusters[i].chars.extend(tail.into_iter().skip(1));
        dead[i + 1] = true;
        clusters[i + 1].joiner = None;
        clusters[i + 1].join_back = false;
        clusters[i + 1].join_fwd = false;
        // A lam-alef style ligature ends in a non-joining letter: it connects
        // backward but never forward to the next cluster.
        clusters[i].join_fwd = false;
    }

    // Compute the contextual form of every surviving base.
    let mut forms = vec![0u32; n];
    for i in 0..n {
        if dead[i] || clusters[i].joiner.is_none() || lig_form[i] != 0 {
            continue;
        }
        let c = clusters[i].joiner.unwrap();
        let (iso, fin, ini, med) = form_of(c);
        if iso == 0 {
            continue;
        }
        let prev = (0..i).rev().find(|&j| !dead[j] && clusters[j].joiner.is_some());
        let next = ((i + 1)..n).find(|&j| !dead[j] && clusters[j].joiner.is_some());
        let join_prev = prev.is_some_and(|j| clusters[i].join_back && clusters[j].join_fwd);
        let join_next = next.is_some_and(|j| clusters[i].join_fwd && clusters[j].join_back);
        forms[i] = match (join_prev, join_next) {
            (true, true) => med,
            (false, true) => ini,
            (true, false) => fin,
            (false, false) => iso,
        };
        if forms[i] == 0 {
            // Fall back through the available forms.
            forms[i] = [fin, ini, med, iso]
                .into_iter()
                .find(|&f| f != 0)
                .unwrap_or(0);
        }
    }

    // Emit clusters in reverse (visual) order.
    for i in (0..n).rev() {
        if dead[i] {
            continue;
        }
        let cl = &clusters[i];
        let mut first = true;
        for &c in &cl.chars {
            if first {
                first = false;
                let cp = if lig_form[i] != 0 {
                    lig_form[i]
                } else if forms[i] != 0 {
                    forms[i]
                } else {
                    c as u32
                };
                if let Some(ch) = char::from_u32(cp) {
                    out.push(ch);
                    continue;
                }
            }
            out.push(c);
        }
    }
}

/// Rewrites Arabic runs in `text` into shaped, visually-ordered form.
/// Arabic words separated only by whitespace form one run, so the whole
/// phrase is reordered — not just the letters inside each word.
/// Returns `None` when the text contains no Arabic-block characters.
pub(crate) fn reshape(text: &str) -> Option<String> {
    if !text.chars().any(is_arabic_block) {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < n {
        if !is_arabic_block(chars[i]) {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        // Segment runs from the first Arabic char through the last one,
        // allowing whitespace inside so whole phrases reorder together.
        // Trailing whitespace stays outside the reversed run.
        let start = i;
        let mut scan_end = i;
        while scan_end < n
            && (is_arabic_block(chars[scan_end]) || chars[scan_end].is_whitespace())
        {
            scan_end += 1;
        }
        let mut end = scan_end;
        while end > start && chars[end - 1].is_whitespace() {
            end -= 1;
        }
        shape_run(&chars[start..end], &mut out);
        i = end;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cps(s: &str) -> Vec<u32> {
        s.chars().map(|c| c as u32).collect()
    }

    #[test]
    fn no_arabic_is_none() {
        assert_eq!(reshape("hello world 123"), None);
        assert_eq!(reshape(""), None);
    }

    #[test]
    fn latin_and_digits_preserved() {
        let out = reshape("hi مرحبا 123 yo").unwrap();
        // Arabic run reversed+shaped between the Latin parts.
        assert!(out.starts_with("hi "));
        assert!(out.ends_with(" 123 yo"));
        let mid = &out[3..out.len() - 7];
        assert!(mid.chars().all(|c| ('\u{FB50}'..='\u{FEFF}').contains(&c)));
    }

    #[test]
    fn section_codes_preserved() {
        let out = reshape("§cمرحبا§r!").unwrap();
        assert!(out.starts_with('§'));
        assert!(out.contains('§'));
        assert!(out.ends_with('!'));
    }

    #[test]
    fn reh_breaks_joining() {
        // "تجربة": reh (ر) does not join forward, splitting the word into
        // two joined parts; all five letters keep distinct glyphs.
        let out = reshape("تجربة").unwrap();
        let v = cps(&out);
        assert_eq!(v.len(), 5);
        assert!(v.iter().all(|&c| (0xFB50..=0xFEFF).contains(&c)));
    }

    #[test]
    fn lam_alef_ligature() {
        // لا at word start uses the isolated lam-alef ligature FEFB.
        let out = reshape("لا").unwrap();
        assert_eq!(cps(&out), vec![0xFEFB]);
        // With a preceding joiner the final form FEFC applies: "قلا"? use سلام-style.
        let out2 = reshape("سلام").unwrap();
        assert!(cps(&out2).contains(&0xFEFC));
    }

    #[test]
    fn mixed_run_reverses_per_run() {
        let out = reshape("abc سلام def").unwrap();
        assert!(out.starts_with("abc "));
        assert!(out.ends_with(" def"));
    }
}

#[cfg(test)]
mod phrase_tests {
    use super::*;

    #[test]
    fn whole_phrase_reorders() {
        // Two Arabic words: the second must appear left of the first.
        let out = reshape("سلام بالعالم").unwrap();
        let first_word_end = out.find(' ').unwrap();
        // The visual-left word is "بالعالم" shaped+reversed; check the
        // space sits between the two visual words.
        assert!(first_word_end > 0);
        // Compare against shaping each word alone, reversed order.
        let w1 = reshape("سلام").unwrap();
        let w2 = reshape("بالعالم").unwrap();
        assert_eq!(out, format!("{w2} {w1}"));
    }

    #[test]
    fn latin_boundaries_hold() {
        // "hi مرحبا there": space before Arabic has no Arabic before it,
        // space after has no Arabic after — both stay put.
        let out = reshape("hi مرحبا there").unwrap();
        assert!(out.starts_with("hi "));
        assert!(out.ends_with(" there"));
    }
}

#[cfg(test)]
mod regression_tests {
    use super::*;

    #[test]
    fn as_salamu_alaykum() {
        // Reference visual-order output: full phrase reversed, letters
        // shaped, lam-alef ligated, no discretionary ligatures.
        assert_eq!(
            reshape("السلام عليكم").unwrap(),
            "ﻢﻜﻴﻠﻋ ﻡﻼﺴﻟﺍ"
        );
    }

    #[test]
    fn lam_alef_blocks_forward_join() {
        // The letter after a lam-alef ligature must not join to it:
        // م in "سلام" takes the isolated form.
        let out = reshape("سلام").unwrap();
        assert!(out.contains('\u{FEFC}')); // final lam-alef ligature
        assert!(out.contains('\u{FEE1}')); // isolated meem
    }
}
