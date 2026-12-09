//! Reference-list tests for the syllable validator (issue P1-03).

use happy_telex_core::syllable::{can_extend_to_syllable, is_valid_syllable};

/// Generated from spelling rules by `tools/syllables/generate.py` (D26).
const GENERATED: &str = include_str!("data/vi_syllables.txt");

/// Real syllables written by hand for this project, independent of both rule
/// encodings. Covers every rhyme family and the tricky spellings.
const REAL: &str = "
a á à ả ạ ai ăn ăng ắt ấm ẩm ân ấp ất âu ấy anh ánh ảnh ạch ách
ba bà bác bạch bài bàn bản bạn bánh bao báo bắc bằng bắp bận bất bầu bây bé bẻ bẹp
bên bếp bệnh bia bích biển biết biếu bình bịt bò bóc bói bom bóng bọt bố bốc bội
bốn bông bột bơ bởi bơm bớt bú bùa bục bụi bùn bùng búp bút buộc buổi buồm buồn
buông buốt bực bưng bước bưởi bướm bướng bướu boong
ca cá cà cả cách cái cam cạn càng cánh cao cáo cát cau cày căn cắp cắt cầm cần cấp
cật cầu cây cò cọc còi còn coóc cổ cốc cối cơm cờ cơn cú củ cúc cũ cùng cúp cụt
cuốc cuối cuộn cuống cửa cực cưng cười cướp cứu cừu
che chém chén chèo chép chết chi chỉ chìa chích chim chín chính chịu chó chọc chọi
chọn chót chỗ chốc chối chôn chồng chộp chợ chơi chớp chú chua chúc chùi chùm
chúng chụp chút chuộc chuối chuồng chuột chữ chưa chức chửi chừng chương chước
da dạ dài dám dân dập dầu dây dễ dệt dịch diêm diễn diệt diều dính dịp dịu dọc dọn
dòng dốc dối dồn dơ dời dù dục dùng dưa dứt dược dương dưới
đá đã đại đạo đánh đạp đặt đâu đầy đẻ đem đen đẹp đêm đến đều đi địa đích điếc
điểm điện điếu đỉnh đinh đó đọc đỏ đói đòn đóng đô độc đối đồng đơn đợt đủ đua
đúc đùi đun đúng đuốc đuôi đuổi đưa đức đừng được đường
gà gác gạch gãi gan gang gánh gạo gặp gần gấp gật gấu gây ghe ghẹ ghen ghép ghét
ghế ghềnh ghi ghim gì gìn gió giỏi giòn giọng giỏ giờ giới giũ giúp giữ giữa giường
giếng gõ góc gói gom góp gót gốc gối gồm gỗ gộp gợn góa gù gục gửi gừng gươm gượng
hai hàm hán hạn hàng hạnh hào hát hay hắt hầm hận hấp hầu hẹn hẹp hét heo hề hến
hết hiếm hiền hiểu hình hít họ học hỏi hòm hòn hồng hộp hột hơi hơn hợp hú huơ hút
huy huých huỳnh huyện huyết hưng hươu hưởng hoa hòa hoà hoàn hoang hoạch hoạt hoắc
hoặc hoe hoen hoét huênh
ích ỉa im in ít inh
kéo kém kén kẹp kẹt kê kếch kêu kệ kể kênh kết kìa kia kịch kim kín kinh kíp kịp
kiếm kiện kiêng kiếp kiệt kiều kỹ kĩ
khá khác khách khai khám khàn khảo khắc khăn khắp khấn khẩu khe khen khét khế khi
khích khiêm khiến khiêng khiếp khinh khít khóc khói khom khô khốc khối khổng khờ
khởi khớp khu khúc khui khùng khuya khuyên khuyết khuỷu khuấy khuất khuân khuâng
khuếch khuyếch khư khứ khựng khước khương khoa khóa khoá khoai khoái khoan khoảng khoanh
khoắng khoe khỏe khoẻ khoét
lá lạc lách lại làm làn làng lành lao lát lau lay lăn lắc lắm lắp lặt lầm lần lập
lật lâu lấy le lém leo lép lê lệch lên lệnh lết lều lì lịch linh lít liu liềm liên
liệng liệt liêu lo lọc lòng lót lô lốc lối lộn lồng lốp lột lơ lời lớn lớp lu lúa
lúc lụi lún lùng lụt luộc luôn luống lừa lực lưng lưu lược lưới lườm lươn lương lướt
loa loài loan loạn loang loay loắt loe lý lí
mà mạch mai màn mang manh mào mát may mắm măng mắt mầm mận mập mất mây me mẹ mèo mép
mét mê mệnh mềm mến mệt mếu mỉa mím minh mít miếng miền mía mo móc mỏi món mong một
mỗi mồm mộng mốt mơ mới mù mùa múc mũi múp mút muộn muối muốn mướt mưa mức mừng mưu
mười mướp mượn mương mỹ
na nách nài nam nàng nanh nào nạp nát này nắm nắn nắng nắp nấm nâng nấp nấu nè nem
nén nét nếm nền nết nêu nín ninh nịt niêm niên niềm no nóc nói non nóng nô nối nôn
nông nốt nơ nơi nợ nu núi núm nung núp nút nuôi nuốt nữ nửa nực nước nương
nhà nhạc nhai nhám nhàn nhang nhanh nháp nhát nhau nhắc nhắm nhắn nhặt nhấc nhầm
nhân nhất nhẹ nhem nhện nhét nhi nhìn nhịp nhiễm nhiên nhiệt nhiều nho nhọc nhóm
nhọn nhô nhồi nhốt nhớ nhơn nhớt nhu nhúc nhún nhung nhuộm như nhựa nhức nhược
ngà ngạc ngách ngai ngán ngang ngáp ngát ngay ngắm ngắn ngắt ngầm ngân ngất ngây
nghe nghé nghẹn nghẹt nghề nghệ nghênh nghêu nghi nghĩa nghịch nghìn nghiêm nghiền
nghiêng nghiệp ngó ngọc ngõ ngon ngọn ngóng ngọt ngô ngốc ngồi ngôn ngông ngơ ngợi
ngớt ngu ngục ngủ ngụp nguồn nguội ngư ngửa ngực ngửi ngừng người ngượng ngược ngoa
ngoài ngoạm ngoan ngoằn ngoặt ngoảnh ngoáy ngoe ngoẻo nguây nguẩy nguyên nguyện
nguyệt nguýt
o ó ò ọ oai oan oán oanh oách ô ốc ối ốm ôn ông ốp ốt ơ ơi ớt
pin
phá phác phách phải phạm phán phanh pháo pháp phát phay phắt phần phất phẩy phép
phê phết phễu phi phía phích phim phiên phiếu phiền phong phóng phòng phố phổi
phơi phớt phu phúc phủi phun phùng phút phượng phước
quà quả quạ quác quách quai quạt quăn quặc quăng quắt quân quầng quất quấy que quen
quét quê quết quên quền quển quễn quến quện quắp quặp quênh quếch quệch quệt qui quí quít quìn quy quý quỳnh quýt quyền quyết quyển quốc quơ quở
ra rạc rách rán rang ranh rao ráp rát rau ray răn răng rắn rằm rất râu rây rẻ rèm
rèn reo rét rên rệp rết rêu rỉ rích rinh rít riêng riết rõ rọc rồi rơi rời rợn rớt
ru rùa rúc rủi rụng run rung rút ruộng ruồi ruột rửa rực rừng rượu rước rưỡi rương
rượt rộng
sa sạch sai san sang sao sáp sát sau say săn sắp sắt sâm sân sâu sấy se sen sét sên
sếu si sinh sít siêng siêu so sóc sói sóng sót số sốc sông sống sốt sơ sợi sớm sơn
su súc sum sung súp suốt suối suông sứa sức sưng sứt sưởi sườn sương sước soát soạn
tạ tác tách tai tám tan tang tạo tát tay tắc tắm tăng tắt tấc tầm tân tầng tất tây
tẻ tên tết tệ tim tin tinh tít tiếc tiệm tiền tiếng tiếp tiết tiêu to tóc tỏi tóm
tót tố tốc tối tôm tôn tốt tơ tới tu túc túi tung túp tuần tuất tuệ tuy tuyết tuyển
tuổi tuôn tuồng tuột tư tựa tức tửi từng tửu tước tươi tươm tương toa toà tòa toán
toàn toạc toang toát toét
thả thác thách thái tham than thang thanh tháo tháp thau thay thắc thắm thắng thắp
thắt thấm thân thấp thật thâu thấy thẹn theo thép thét thế thềm thênh thi thìa thích
thím thính thịt thiếc thiên thiếp thiết thiêu thiu thóc thói thon thò thô thối thôn
thông thốt thơ thời thơm thớt thu thúc thui thùng thụt thuốc thuôn thuở thủy thuỷ
thuyền thuyết thư thưa thức thường thước thưởng thoa thoái thoải thoát thoăn thoắt
tra trác trách trai tràm tràn tràng tranh trao trát trắc trăm trăn trăng trắng trầm
trân trật trầu tre trẻ treo trét trê trên trêu tri trích trình triệu triển triết
tro tróc trói tròn tróng trót trố trối trống trốn trơ trời trơn trớt trúc trụi trùm
trung trút truồng truy truyền trư trưa trực trưng trước trường trượt
uống ủy uyên uyển ưa ức ửng ước ươm ương ướp ướt
va vác vách vai ván vàng vanh vào vát vay vắng vắt vấp vật vây ve vé ven véo vét về
vết vi vịt vinh viết việc viêm viên việt vò vóc vòi vòm vòng vót vô vốc với vớt vu
vui vun vung vút vuông vuốt vừa vực vững vứt vườn vương vượt voan
xa xác xách xám xanh xào xay xăm xắn xăng xấp xâu xây xe xé xem xen xèo xét xê xệch
xếp xi xích xin xinh xít xíu xiếc xiêm xiên xiềng xiết xiêu xóc xói xóm xong xót xô
xốc xối xôi xông xốp xơ xới xu xúc xui xung xúp xuân xuất xuề xuyên xuống xuồng xuôi
xưa xức xưng xước xương xoa xoài xoay xoáy xoắn xoong
y ý yêm yên yết yêu yếu
";

/// `qu` syllables that were once missing because `ên` and `ăp` after `qu` were
/// not in the rules (P1-03 bug: `tooi queen` stayed English).
const QU_ADDED: &str = "quên quến quền quển quễn quện quắp quặp";

#[test]
fn qu_ên_and_qu_ăp_are_valid() {
    for s in QU_ADDED.split_whitespace() {
        assert!(is_valid_syllable(&chars(s)), "{s} should be valid");
        assert!(
            is_valid_syllable(&chars(&s.to_uppercase())),
            "{s} upper case"
        );
        // Every prefix can still grow into it (early restore must not fire).
        for n in 1..=s.chars().count() {
            let p: Vec<char> = s.chars().take(n).collect();
            assert!(can_extend_to_syllable(&p), "prefix {p:?} of {s}");
        }
    }
}

#[test]
fn ên_and_ăp_after_qu_do_not_open_other_onsets() {
    // The extra rhymes belong to qu only: these are not Vietnamese.
    for s in [
        "tuên", "buên", "khuên", "huên", "xoắp", "hoặp", "oắp", "uên", "quêp",
    ] {
        assert!(!is_valid_syllable(&chars(s)), "{s} should stay invalid");
    }
    // Tone rules still hold: ăp takes sắc or nặng only.
    assert!(!is_valid_syllable(&chars("quăp")));
    assert!(!is_valid_syllable(&chars("quằp")));
}

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn generated() -> impl Iterator<Item = &'static str> {
    GENERATED
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
}

#[test]
fn generated_list_is_large() {
    assert!(generated().count() > 7_000);
}

#[test]
fn every_generated_syllable_validates() {
    let bad: Vec<&str> = generated()
        .filter(|s| !is_valid_syllable(&chars(s)))
        .collect();
    assert!(bad.is_empty(), "{} rejected: {:?}", bad.len(), bad);
}

#[test]
fn every_generated_syllable_validates_in_upper_case() {
    let bad: Vec<String> = generated()
        .map(str::to_uppercase)
        .filter(|s| !is_valid_syllable(&chars(s)))
        .collect();
    assert!(bad.is_empty(), "{} rejected: {:?}", bad.len(), bad);
}

#[test]
fn every_real_syllable_validates() {
    let bad: Vec<&str> = REAL
        .split_whitespace()
        .filter(|s| !is_valid_syllable(&chars(s)))
        .collect();
    assert!(bad.is_empty(), "{} rejected: {:?}", bad.len(), bad);
}

#[test]
fn every_prefix_of_every_syllable_can_extend() {
    let mut bad = Vec::new();
    for s in generated().chain(REAL.split_whitespace()) {
        let c = chars(s);
        for n in 0..=c.len() {
            if !can_extend_to_syllable(&c[..n]) {
                bad.push(c[..n].iter().collect::<String>());
            }
        }
    }
    assert!(bad.is_empty(), "{} prefixes rejected: {:?}", bad.len(), bad);
}

#[test]
fn modern_placement_of_generated_syllables_validates() {
    // Move the tone to the second vowel of open oa, oe, uy (hòa -> hoà).
    let mut checked = 0;
    for s in generated() {
        let c = chars(s);
        let n = c.len();
        if n < 2 {
            continue;
        }
        let (a, b) = (c[n - 2], c[n - 1]);
        let base = |ch: char| -> Option<(char, usize)> {
            const T: [[char; 6]; 4] = [
                ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
                ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
                ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
                ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
            ];
            const Y: [char; 6] = ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'];
            for row in T.iter().chain(std::iter::once(&Y)) {
                if let Some(t) = row.iter().position(|&x| x == ch) {
                    return Some((row[0], t));
                }
            }
            None
        };
        let (Some((ba, ta)), Some((bb, 0))) = (base(a), base(b)) else {
            continue;
        };
        if ta == 0 || !matches!((ba, bb), ('o', 'a') | ('o', 'e') | ('u', 'y')) {
            continue;
        }
        // Skip qu + a/e/y, where the u is part of the onset.
        if n >= 3 && ba == 'u' && c[n - 3] == 'q' {
            continue;
        }
        let row = |x: char| match x {
            'a' => ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
            'e' => ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
            _ => ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
        };
        let mut m = c.clone();
        m[n - 2] = ba;
        m[n - 1] = row(bb)[ta];
        assert!(is_valid_syllable(&m), "{}", m.iter().collect::<String>());
        checked += 1;
    }
    assert!(checked > 100, "{checked}");
}
